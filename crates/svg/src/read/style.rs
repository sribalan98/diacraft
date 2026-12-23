//! The computed style of an element: its presentation attributes, then what the style sheets and its `style` attribute declare, over what it
//! inherits. A value the grammar does not allow is a refusal and not a default, so that no drawing changes its look without a word.

mod props;

use std::rc::Rc;

use diacraft_color::Rgba;
use svgtypes::{FontFamily, FontShorthand, Paint, PaintFallback, parse_font_families};

use super::error::ReadError;
use super::values::{DEFAULT_FONT_SIZE, Measure, colour, length, lengths, numbers, share};
pub(super) use props::Props;

/// The most dashes a `stroke-dasharray` may hold.
const MAX_DASHES: usize = 64;
/// The most bytes of a `font-family` list.
const MAX_FAMILY_BYTES: usize = 1_024;
/// The largest letter, in user units.
const MAX_FONT_SIZE: f64 = 1.0e6;

/// What a `fill` or a `stroke` says.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum PaintSpec {
    None,
    Colour(Tint),
    /// The element's `color`.
    Current,
    /// A paint server in this drawing, with what to use when it cannot be.
    Server(Rc<str>, Option<Fallback>),
}

/// What a paint server's reference falls back to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Fallback {
    None,
    Current,
    Colour(Tint),
}

/// How the ends of a line are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cap {
    Butt,
    Round,
    Square,
}

/// How the corners of a line are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Join {
    Miter,
    Round,
    Bevel,
}

/// Where a text's line sits to its y.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Baseline {
    Alphabetic,
    /// The middle of the lower-case letters.
    Middle,
    /// The middle of the letters' box.
    Central,
    /// The top of the letters hangs from it.
    Hanging,
    /// The bottom of the letters' box rests on it.
    Bottom,
}

/// Which side of the anchor point a text goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Start,
    Middle,
    End,
}

/// The properties an element passes to those in it.
#[derive(Clone, Debug)]
pub(super) struct Style {
    pub fill: PaintSpec,
    pub stroke: PaintSpec,
    pub fill_opacity: f64,
    pub stroke_opacity: f64,
    pub even_odd: bool,
    pub stroke_width: f64,
    pub cap: Cap,
    pub join: Join,
    /// `stroke-miterlimit`: how far a mitred corner may reach, in half widths of the line.
    pub miter_limit: f64,
    /// The join cuts a corner that passes the limit off at the limit (`miter-clip`, `arcs`), and does not make it a bevel.
    pub miter_clips: bool,
    pub dashes: Rc<[f64]>,
    pub color: Tint,
    pub family: Option<Rc<str>>,
    pub font_size: f64,
    pub weight: u16,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub anchor: Anchor,
    pub spaced: bool,
    letter_spaced: bool,
    word_spaced: bool,
    pub baseline: Baseline,
    pub vertical: bool,
    pub right_to_left: bool,
    pub preserve_space: bool,
    pub visible: bool,
    /// `paint-order` paints the line first.
    pub line_first: bool,
    /// `marker-start`, `marker-mid` and `marker-end` set.
    pub markers: [bool; 3],
    /// The product of the `opacity` of the element and those around it.
    pub opacity: f64,
    /// The element's own `opacity`, before those around it.
    own_opacity: f64,
}

/// What an element says for itself and passes to nothing.
#[derive(Clone, Debug, Default)]
pub(super) struct Own {
    pub hidden: bool,
    pub opacity: f64,
    pub clip: Option<String>,
    pub mask: bool,
    pub filter: bool,
    pub blend: bool,
    pub style_transform: bool,
    pub non_scaling: bool,
}

/// A colour and its alpha.
pub(super) type Tint = (Rgba, f64);

impl Style {
    /// The style of the element `props` is of, given the one it inherits, and what it says of itself. Percentages of lengths are of `m`.
    pub(super) fn child(&self, props: &Props<'_, '_>, m: Measure) -> Result<(Style, Own), ReadError> {
        let mut s = self.clone();
        s.font_shorthand(props)?;
        if let Some(v) = props.get("font-size") {
            s.font_size = font_size(v, self.font_size)?;
        }
        let m = Measure { font_size: s.font_size, ..m };
        s.paints(props)?;
        s.lines(props, m)?;
        s.text(props)?;
        if let Some(v) = props.get("visibility") {
            s.visible = !matches!(v, "hidden" | "collapse");
        }
        if let Some(v) = props.el.attr("xml:space") {
            s.preserve_space = v.trim() == "preserve";
        }
        if let Some(v) = props.get("white-space") {
            // `pre-line` keeps its line breaks, which this reader can only hold as spaces, so only the values that keep spaces are preserved.
            s.preserve_space = matches!(v, "pre" | "pre-wrap" | "break-spaces");
        }
        let own = s.own(props)?;
        s.opacity *= own.opacity;
        s.own_opacity = own.opacity;
        Ok((s, own))
    }

    fn paints(&mut self, props: &Props<'_, '_>) -> Result<(), ReadError> {
        if let Some(v) = props.get("color") {
            let (c, a) = colour(v).ok_or_else(|| malformed("an unreadable colour"))?;
            self.color = (c, a);
        }
        if let Some(v) = props.get("fill") {
            self.fill = paint(v)?;
        }
        if let Some(v) = props.get("stroke") {
            self.stroke = paint(v)?;
        }
        if let Some(v) = props.get("fill-opacity") {
            self.fill_opacity = opacity(v)?;
        }
        if let Some(v) = props.get("stroke-opacity") {
            self.stroke_opacity = opacity(v)?;
        }
        if let Some(v) = props.get("fill-rule") {
            self.even_odd = match v {
                "evenodd" => true,
                "nonzero" => false,
                _ => return Err(malformed("an unreadable fill rule")),
            };
        }
        if let Some(v) = props.get("paint-order") {
            // The order lists what is painted first; a list that names the line before the fill paints the line first.
            let fill = v.find("fill");
            self.line_first = v.find("stroke").is_some_and(|s| fill.is_none_or(|f| s < f));
        }
        for (i, name) in ["marker-start", "marker-mid", "marker-end"].into_iter().enumerate() {
            if let Some(v) = props.get(name).or_else(|| props.get("marker"))
                && let Some(slot) = self.markers.get_mut(i)
            {
                *slot = v != "none";
            }
        }
        Ok(())
    }

    fn lines(&mut self, props: &Props<'_, '_>, m: Measure) -> Result<(), ReadError> {
        if let Some(v) = props.get("stroke-width") {
            self.stroke_width = length(v, m).filter(|n| *n >= 0.0).ok_or_else(|| malformed("an unreadable line width"))?;
        }
        if let Some(v) = props.get("stroke-linecap") {
            self.cap = match v {
                "butt" => Cap::Butt,
                "round" => Cap::Round,
                "square" => Cap::Square,
                _ => return Err(malformed("an unreadable line cap")),
            };
        }
        if let Some(v) = props.get("stroke-linejoin") {
            self.join = match v {
                "miter" | "miter-clip" | "arcs" => Join::Miter,
                "round" => Join::Round,
                "bevel" => Join::Bevel,
                _ => return Err(malformed("an unreadable line join")),
            };
            self.miter_clips = matches!(v, "miter-clip" | "arcs");
        }
        // A value that is no limit is ignored, as CSS ignores it, and not refused: the limit changes no shape this reader makes, only what a clip
        // path has to hold.
        if let Some(limit) = props.get("stroke-miterlimit").and_then(|v| numbers(v, 1)).and_then(|l| l.first().copied()).filter(|n| *n >= 0.0) {
            self.miter_limit = limit;
        }
        if let Some(v) = props.get("stroke-dasharray") {
            self.dashes = dashes(v, m)?;
        }
        Ok(())
    }

    fn font_shorthand(&mut self, props: &Props<'_, '_>) -> Result<(), ReadError> {
        let Some(v) = props.get("font") else { return Ok(()) };
        if v.len() > MAX_FAMILY_BYTES {
            return Err(ReadError::TooLarge { what: "bytes of font names", limit: MAX_FAMILY_BYTES as u64 });
        }
        let f = FontShorthand::from_str(v).map_err(|_| malformed("an unreadable font"))?;
        let parent = self.font_size;
        // The size may carry a line height (`12px/14px`), which lays text out only in boxes.
        let size = f.font_size.split('/').next().unwrap_or_default().trim();
        self.font_size = font_size(size, parent)?;
        self.family = family(f.font_family)?;
        self.italic = f.font_style.is_some();
        self.weight = match f.font_weight {
            Some(w) => weight(w, self.weight)?,
            None => 400,
        };
        Ok(())
    }

    fn text(&mut self, props: &Props<'_, '_>) -> Result<(), ReadError> {
        if let Some(v) = props.get("font-family") {
            self.family = family(v)?;
        }
        if let Some(v) = props.get("font-weight") {
            self.weight = weight(v, self.weight)?;
        }
        if let Some(v) = props.get("font-style") {
            self.italic = v.starts_with("italic") || v.starts_with("oblique");
        }
        if let Some(v) = props.get("text-decoration").or_else(|| props.get("text-decoration-line")) {
            self.underline = v.contains("underline");
            self.strike = v.contains("line-through");
        }
        if let Some(v) = props.get("text-anchor") {
            self.anchor = match v {
                "start" => Anchor::Start,
                "middle" => Anchor::Middle,
                "end" => Anchor::End,
                _ => return Err(malformed("an unreadable text anchor")),
            };
        }
        if let Some(v) = props.get("letter-spacing") {
            self.letter_spaced = is_spacing(v);
        }
        if let Some(v) = props.get("word-spacing") {
            self.word_spaced = is_spacing(v);
        }
        self.spaced = self.letter_spaced || self.word_spaced;
        if let Some(v) = props.get("dominant-baseline").or_else(|| props.get("alignment-baseline")) {
            self.baseline = match v {
                "middle" => Baseline::Middle,
                "central" => Baseline::Central,
                "hanging" | "text-before-edge" | "text-top" | "before-edge" => Baseline::Hanging,
                "text-after-edge" | "after-edge" | "text-bottom" | "ideographic" => Baseline::Bottom,
                _ => Baseline::Alphabetic,
            };
        }
        if let Some(v) = props.get("writing-mode") {
            self.vertical = matches!(v, "tb" | "tb-rl" | "vertical-rl" | "vertical-lr");
        }
        if let Some(v) = props.get("direction") {
            self.right_to_left = v == "rtl";
        }
        Ok(())
    }

    fn own(&self, props: &Props<'_, '_>) -> Result<Own, ReadError> {
        let mut own = Own { opacity: 1.0, ..Own::default() };
        own.hidden = props.get("display") == Some("none");
        if props.inherits("opacity") {
            own.opacity = self.own_opacity;
        } else if let Some(v) = props.get("opacity") {
            own.opacity = opacity(v)?;
        }
        own.clip = props.get("clip-path").filter(|v| *v != "none").map(str::to_owned);
        own.mask = props.get("mask").is_some_and(|v| v != "none");
        own.filter = props.get("filter").is_some_and(|v| v != "none");
        own.blend = props.get("mix-blend-mode").is_some_and(|v| v != "normal");
        own.non_scaling = props.get("vector-effect") == Some("non-scaling-stroke");
        own.style_transform = props.declares("transform");
        Ok(own)
    }

    /// The colour `current` stands for.
    pub(super) fn resolve(&self, paint: Fallback) -> Option<Tint> {
        match paint {
            Fallback::None => None,
            Fallback::Current => Some(self.color),
            Fallback::Colour(t) => Some(t),
        }
    }
}

impl Default for Style {
    fn default() -> Style {
        Style {
            fill: PaintSpec::Colour((Rgba::BLACK, 1.0)),
            stroke: PaintSpec::None,
            fill_opacity: 1.0,
            stroke_opacity: 1.0,
            even_odd: false,
            stroke_width: 1.0,
            cap: Cap::Butt,
            join: Join::Miter,
            miter_limit: 4.0,
            miter_clips: false,
            dashes: Rc::from([]),
            color: (Rgba::BLACK, 1.0),
            family: None,
            font_size: DEFAULT_FONT_SIZE,
            weight: 400,
            italic: false,
            underline: false,
            strike: false,
            anchor: Anchor::Start,
            spaced: false,
            letter_spaced: false,
            word_spaced: false,
            baseline: Baseline::Alphabetic,
            vertical: false,
            right_to_left: false,
            preserve_space: false,
            visible: true,
            line_first: false,
            markers: [false; 3],
            opacity: 1.0,
            own_opacity: 1.0,
        }
    }
}

fn malformed(what: &'static str) -> ReadError {
    ReadError::Malformed { element: "style", what }
}

/// A `fill` or `stroke` value.
fn paint(text: &str) -> Result<PaintSpec, ReadError> {
    let tint = |c: svgtypes::Color| (Rgba { r: c.red, g: c.green, b: c.blue, a: 255 }, f64::from(c.alpha) / 255.0);
    match Paint::from_str(text) {
        Ok(Paint::None | Paint::ContextFill | Paint::ContextStroke) => Ok(PaintSpec::None),
        Ok(Paint::Inherit) => Err(malformed("an inherited paint here")),
        Ok(Paint::CurrentColor) => Ok(PaintSpec::Current),
        Ok(Paint::Color(c)) => Ok(PaintSpec::Colour(tint(c))),
        Ok(Paint::FuncIRI(id, fallback)) => Ok(PaintSpec::Server(
            Rc::from(id),
            fallback.map(|f| match f {
                PaintFallback::None => Fallback::None,
                PaintFallback::CurrentColor => Fallback::Current,
                PaintFallback::Color(c) => Fallback::Colour(tint(c)),
            }),
        )),
        Err(_) => Err(if text.trim_start().starts_with("url(") {
            ReadError::Unsupported { features: vec![super::error::Feature::ExternalReference] }
        } else {
            malformed("an unreadable colour")
        }),
    }
}

/// An opacity: a number or a percentage, held to 0 and 1.
fn opacity(text: &str) -> Result<f64, ReadError> {
    share(text).map(|n| n.clamp(0.0, 1.0)).ok_or_else(|| malformed("an unreadable opacity"))
}

fn font_size(text: &str, parent: f64) -> Result<f64, ReadError> {
    let keyword = match text {
        "xx-small" => Some(9.0),
        "x-small" => Some(10.0),
        "small" => Some(13.0),
        "medium" => Some(16.0),
        "large" => Some(18.0),
        "x-large" => Some(24.0),
        "xx-large" => Some(32.0),
        "smaller" => Some(parent / 1.2),
        "larger" => Some(parent * 1.2),
        _ => None,
    };
    keyword
        .or_else(|| length(text, Measure { percent_of: parent, font_size: parent }))
        .filter(|n| (0.0..=MAX_FONT_SIZE).contains(n))
        .ok_or_else(|| malformed("an unreadable font size"))
}

fn weight(text: &str, parent: u16) -> Result<u16, ReadError> {
    Ok(match text {
        "normal" => 400,
        "bold" => 700,
        "bolder" => parent.saturating_add(300).min(900),
        "lighter" => parent.saturating_sub(300).max(100),
        _ => share(text).filter(|n| (1.0..=1000.0).contains(n)).ok_or_else(|| malformed("an unreadable font weight"))? as u16,
    })
}

/// A CSS quoted family with its backslash escapes taken out.
fn unescape(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut chars = name.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                out.push(next);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The first family of a `font-family` list, with a generic family given the name of an open face of its kind.
fn family(text: &str) -> Result<Option<Rc<str>>, ReadError> {
    if text.len() > MAX_FAMILY_BYTES {
        return Err(ReadError::TooLarge { what: "bytes of font names", limit: MAX_FAMILY_BYTES as u64 });
    }
    let quoted = text.trim_start().starts_with('\'') || text.trim_start().starts_with('"');
    let families = parse_font_families(text).map_err(|_| malformed("an unreadable font family"))?;
    Ok(families.into_iter().next().map(|f| match f {
        FontFamily::Named(name) => {
            let name = if quoted { unescape(&name) } else { name };
            Rc::from(name.chars().filter(|c| !c.is_control()).take(255).collect::<String>().as_str())
        }
        FontFamily::Serif => Rc::from("Liberation Serif"),
        FontFamily::Monospace => Rc::from("Liberation Mono"),
        FontFamily::SansSerif | FontFamily::Cursive | FontFamily::Fantasy => Rc::from("Liberation Sans"),
    }))
}

/// Whether a `letter-spacing` or `word-spacing` value is more than `normal`.
fn is_spacing(text: &str) -> bool {
    !(text == "normal" || share(text) == Some(0.0) || length(text, Measure { percent_of: 0.0, font_size: DEFAULT_FONT_SIZE }) == Some(0.0))
}

fn dashes(text: &str, m: Measure) -> Result<Rc<[f64]>, ReadError> {
    if text == "none" {
        return Ok(Rc::from([]));
    }
    let list = lengths(text, m, MAX_DASHES).ok_or_else(|| malformed("an unreadable dash pattern"))?;
    if list.iter().any(|d| *d < 0.0) {
        return Err(malformed("a negative dash"));
    }
    // A pattern that is all zeros draws a solid line.
    if list.iter().sum::<f64>() <= 0.0 { Ok(Rc::from([])) } else { Ok(Rc::from(list)) }
}
