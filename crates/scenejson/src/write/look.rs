//! The colours, the line and the corners of a scene's elements.
use diacraft_color::Rgba;

use super::place::{BoxKind, px};
use crate::paint;
use crate::scene::Element;
use crate::setting::Setting;
use crate::tables::{Dash, WIDEST_STROKE};

const TRANSPARENT: &str = "transparent";
/// The width of a line that a drawing gives none, and the least one that is written, px.
const THIN_PX: f64 = 1.;
const LEAST_PX: f64 = 0.5;

/// A colour, and how much of what is behind it shows through, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ink {
    pub colour: Rgba,
    pub transparency: f64,
}
/// How an element is drawn. `None` for no line, and for no fill.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Look {
    pub line: Option<Ink>,
    pub fill: Option<Ink>,
    /// The width of the line as it is drawn, px.
    pub width: f64,
    pub dash: Dash,
}

impl Look {
    /// Write the look into the fields of `element`.
    pub(super) fn apply(&self, element: &mut Element) {
        // What nobody sees is no line and no fill.
        let seen = |ink: Option<Ink>| ink.map(|ink| Ink { transparency: held(ink.transparency), ..ink }).filter(|ink| alpha(ink.transparency) > 0);
        let shown = [self.line, self.fill].map(seen);
        let dash = if shown[0].is_some() { self.dash } else { Dash::Solid };
        let mut each = shown.iter().flatten().map(|ink| ink.transparency);
        let first = each.next().unwrap_or(0.);
        // One transparency for all the element draws is its opacity; two are each colour's own.
        let whole = each.all(|t| (t - first).abs() < 1e-9);
        let [line, fill] = shown.map(|ink| Setting::Text(ink.map_or_else(|| TRANSPARENT.to_owned(), |ink| colour(ink, whole))));
        element.stroke = line;
        element.background = fill;
        element.opacity = Setting::Number(f64::from(if whole { opacity(first) } else { 100 }));
        element.stroke_width = Setting::Number(stroke_width(self.width, dash));
        element.stroke_style = Setting::Text(dash.name().to_owned());
        element.fill_style = Setting::Text("solid".to_owned());
        // A drawing has clean lines.
        element.roughness = Setting::Number(0.);
    }
}

/// A transparency within 0 to 1; one that is no number is none.
fn held(transparency: f64) -> f64 {
    if transparency.is_nan() { 0. } else { transparency.clamp(0., 1.) }
}
/// The `opacity` of an element of one transparency: 100 for none.
pub(super) fn opacity(transparency: f64) -> u8 {
    (100. * (1. - transparency)).round() as u8
}
/// The alpha of a colour of its own transparency: 255 for none.
pub(super) fn alpha(transparency: f64) -> u8 {
    (255. * (1. - transparency)).round() as u8
}
fn colour(ink: Ink, opaque: bool) -> String {
    let Rgba { r, g, b, .. } = ink.colour;
    match alpha(ink.transparency) {
        _ if opaque => format!("#{r:02x}{g:02x}{b:02x}"),
        255 => format!("#{r:02x}{g:02x}{b:02x}"),
        alpha => format!("#{r:02x}{g:02x}{b:02x}{alpha:02x}"),
    }
}

/// The `strokeWidth` that is drawn `width` px wide: a dashed or dotted line is drawn a little wider than it says.
pub(super) fn stroke_width(width: f64, dash: Dash) -> f64 {
    let said = px(if dash == Dash::Solid { width } else { width - paint::DASH_EXTRA_PX });
    if said >= LEAST_PX { said.min(WIDEST_STROKE) } else { THIN_PX }
}

/// Whether the corners of a box element are drawn with the radius `radius`, px, and as it is here: a rectangle's of at most a quarter of its shorter side. The source editor rounds a
/// diamond's corners by other sides.
pub fn corner_is_kept(kind: BoxKind, width: f64, height: f64, radius: f64) -> bool {
    kind == BoxKind::Rectangle
        && paint::radius_on(width.min(height), 3., Some(radius)).is_some_and(|drawn| (drawn - radius).abs() <= 1e-6 * radius.max(1.))
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/scenejson/src/write/look/kani_proofs.rs"]
mod kani_proofs;
