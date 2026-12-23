//! How the source editor paints an element: its CSS colour strings, the width of its stroke and the radius of its rounded corners.
use crate::{scene::Element, setting::Setting, tables::Dash};
use diacraft_color::Rgba;
use std::borrow::Cow;

/// The longest colour string read: a longer one is no colour.
const MAX_COLOUR_BYTES: usize = 256;
/// The stroke width, in scene pixels, of an element whose file leaves it out or writes 0.
const DEFAULT_STROKE_PX: f64 = 2.0;
/// A frame's outline is drawn this wide, whatever its own stroke fields say.
const FRAME_STROKE_PX: f64 = 2.0;
/// A frame's corners are drawn with this radius, whatever its own roundness field says.
pub(crate) const FRAME_RADIUS_PX: f64 = 8.0;
/// A dashed or dotted line is drawn this much wider than its stroke width.
pub(crate) const DASH_EXTRA_PX: f64 = 0.5;
/// A freehand stroke's base diameter, in stroke widths: with pressure, and for `strokeOptions.variability` `constant`.
const PRESSURE_DIAMETER: f64 = 4.25;
const CONSTANT_DIAMETER: f64 = 1.4;
/// The adaptive corner radius of a roundness of type 3 with no `value`, and the share of a side the other types take.
const ADAPTIVE_RADIUS_PX: f64 = 32.0;
const PROPORTIONAL_RADIUS: f64 = 0.25;

/// The stroke colour of an element that names none.
pub(crate) const STROKE: Rgba = Rgba::rgb(0x1e, 0x1e, 0x1e);
/// The outline of a frame.
pub(crate) const FRAME: Rgba = Rgba::rgb(0xbb, 0xbb, 0xbb);

/// The schemes of the links a drawing keeps as a person's way to somewhere else.
const FOLLOWED: [&str; 3] = ["http", "https", "mailto"];

/// Whether any of the colour shows: an alpha of 0 is transparent.
pub(crate) fn shows(c: Rgba) -> bool {
    c.a > 0
}

/// The share of the colour that shows, 0 to 1.
pub(crate) fn alpha(c: Rgba) -> f64 {
    f64::from(c.a) / 255.0
}

/// `#RRGGBB`, without the alpha: the text of a colour cell.
pub(crate) fn cell_text(c: Rgba) -> String {
    format!("#{}", c.hex())
}

/// The colour a CSS colour string names: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, a colour name, `transparent`, `rgb()`, `rgba()`, `hsl()` or `hsla()`.
pub(crate) fn parse(text: &str) -> Option<Rgba> {
    if text.len() > MAX_COLOUR_BYTES {
        return None;
    }
    let c: svgtypes::Color = percent_alpha(text).parse().ok()?;
    Some(Rgba::rgba(c.red, c.green, c.blue, c.alpha))
}

/// CSS lets the alpha of `rgb()` and `rgba()` be a percentage, which the parser takes for `hsl()` only: write it as a share of 1.
fn percent_alpha(text: &str) -> Cow<'_, str> {
    rewrite_percent_alpha(text.trim()).map_or(Cow::Borrowed(text), Cow::Owned)
}

fn rewrite_percent_alpha(text: &str) -> Option<String> {
    if !text.get(..3)?.eq_ignore_ascii_case("rgb") {
        return None;
    }
    let body = text.strip_suffix(')')?.trim_end().strip_suffix('%')?;
    let separator = |c: char| c == ',' || c == '/' || c.is_ascii_whitespace();
    let (head, number) = body.split_at_checked(body.rfind(separator)?.checked_add(1)?)?;
    // Only a fourth argument is the alpha.
    let (_, before) = head.split_once('(')?;
    if before.split(separator).filter(|p| !p.is_empty()).count() != 3 {
        return None;
    }
    let share = number.parse::<f64>().ok().filter(|n| n.is_finite())? / 100.0;
    Some(format!("{head}{})", share.clamp(0.0, 1.0)))
}

/// Whether a link is a web or an email address, its scheme with its colon, and holds no control character.
pub(crate) fn is_followed(link: &str) -> bool {
    link.split_once(':').is_some_and(|(scheme, _)| FOLLOWED.iter().any(|known| scheme.eq_ignore_ascii_case(known)))
        && !link.chars().any(char::is_control)
}

/// Whether the element's `backgroundColor` is a colour that shows.
pub(crate) fn fill_shows(e: &Element) -> bool {
    matches!(&e.background, Setting::Text(s) if parse(s).is_some_and(shows))
}

/// Whether the element's outline paints anything: a frame's always does, and a stroke with no usable colour takes the default one.
pub(crate) fn stroke_shows(e: &Element) -> bool {
    is_frame(&e.kind) || !matches!(&e.stroke, Setting::Text(s) if parse(s).is_some_and(|c| !shows(c)))
}

pub(crate) fn is_frame(kind: &str) -> bool {
    matches!(kind, "frame" | "magicframe")
}

/// The width the element's stroke is drawn at, in scene pixels: a little over its stroke width when dashed or dotted.
/// A freehand stroke's is its base diameter, several stroke widths.
pub(crate) fn line_px(e: &Element) -> f64 {
    if is_frame(&e.kind) {
        return FRAME_STROKE_PX;
    }
    let width = match e.stroke_width {
        Setting::Number(n) if n.is_finite() && n > 0.0 && n <= 10_000.0 => n,
        _ => DEFAULT_STROKE_PX,
    };
    if e.kind == "freedraw" {
        return width * if e.constant_width { CONSTANT_DIAMETER } else { PRESSURE_DIAMETER };
    }
    match &e.stroke_style {
        Setting::Text(style) if Dash::called(style) != Dash::Solid => width + DASH_EXTRA_PX,
        _ => width,
    }
}

/// The corner radius of a rounded rectangle or diamond in scene pixels, or `None` for sharp corners.
pub(crate) fn corner_radius(e: &Element) -> Option<f64> {
    if !matches!(e.roundness, Setting::Object) {
        return None;
    }
    // The side the radius is a share of: a diamond's is half its width.
    let side = match e.kind.as_str() {
        "rectangle" => e.width.min(e.height),
        "diamond" => e.width * 0.5,
        _ => return None,
    };
    radius_on(side, e.corner.kind?, e.corner.value).filter(|r| *r > 0.0)
}

/// Types 1 and 2 take a quarter of the side; type 3 takes `value` (32 when left out), or a quarter of a side too short for it.
pub(crate) fn radius_on(side: f64, kind: f64, value: Option<f64>) -> Option<f64> {
    let share = side * PROPORTIONAL_RADIUS;
    if kind == 1.0 || kind == 2.0 {
        return Some(share);
    }
    if kind != 3.0 {
        return None;
    }
    let fixed = value.filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(ADAPTIVE_RADIUS_PX);
    Some(if share <= fixed { share } else { fixed })
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/scenejson/src/paint/kani_proofs.rs"]
mod kani_proofs;
