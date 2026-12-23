//! Style strings (S-R1 to S-R9, S-R17 to S-R23): a cell's `style` attribute read into a typed [`Style`] of the keys the importer reads, resolved against the stylesheet.
//!
//! [`grammar`] splits a string into pieces (S-R1); [`defaults`], [`named`] and [`keys`] give a kind's defaults, the named styles and how each key's value is read
//! (S-R5, S-R7 to S-R9); [`colour`] reads colours (S-R17). [`StyleCache::resolve`] gives a cell's [`Style`], and [`Style::paints`] resolves its colour keywords.
//!
//! **Each distinct style text is parsed once** and shared, and every loop charges its units before it runs. **A cell is never failed for a style value**: a bad
//! value drops its key, so that the built-in value applies, with one `drawio_style_bad_value` for the key (S-R5, S-R17). A key the importer does not read is
//! counted by [`StyleCache::finish`] (S-R6, S-R38); the effect keys are flags that the model counts (`Key::is_effect`).
//! **A style is never expanded and no value is copied out of it whole**: its text values (a picture's data URI, a stencil) are places in the one copy of its
//! text that the [`Style`] holds, and `image=def(n)` and `shape=def(n)` are read as text whose `def` [`keys::def_ref`] names.

pub mod colour;
pub mod defaults;
pub mod grammar;
pub mod keys;
pub mod named;

mod direction;
mod h_align;
mod ignored;
mod paints;
mod resolver;
mod style_cache;
mod text_direction;
mod v_align;

pub use colour::{Colour, Spec};
pub use defaults::CellKind;
pub use direction::Direction;
pub use h_align::HAlign;
pub use ignored::{MAX_IGNORED_NAME_CHARS, MAX_IGNORED_NAMES};
pub use keys::{Key, Ty};
pub use paints::Paints;
pub use style_cache::{StyleCache, TOP_IGNORED};
pub use text_direction::TextDirection;
pub use v_align::VAlign;

use ignored::Ignored;
use resolver::Resolver;
use std::sync::Arc;

/// The classes of warning this module notes (M-WARN).
pub mod warn {
    /// A value that is not what its key reads (S-R5, S-R17): one for each key name.
    pub const STYLE_BAD_VALUE: &str = "drawio_style_bad_value";
    /// Keys the importer does not read, the twenty most frequent with their counts (S-R6, S-R38).
    pub const STYLE_KEYS_IGNORED: &str = "drawio_style_keys_ignored";
}

/// The shadow `shadow=1` draws (S-R9): black at 0.25 opacity, offset 2 px to the right and 3 px down.
pub const SHADOW_COLOUR: Colour = Colour::BLACK;
/// The opacity of the shadow of S-R9, 0 to 1.
pub const SHADOW_OPACITY: f64 = 0.25;
/// The offset of the shadow of S-R9 in px: right and down.
pub const SHADOW_OFFSET: (f64, f64) = (2.0, 3.0);

/// The family a label has when no style names one (S-R9; draw.io's `DEFAULT_FONTFAMILY`): a list whose first name, `Arial`, is the one the text of a shape takes.
pub const DEFAULT_FONT_FAMILY: &str = "Arial,Helvetica";

/// The keys that hold a colour, in the order of [`Paints`].
const PAINT_KEYS: [Key; 7] =
    [Key::FillColor, Key::StrokeColor, Key::FontColor, Key::GradientColor, Key::LabelBackgroundColor, Key::SwimlaneFillColor, Key::LabelBorderColor];

/// The most numbers a `dashPattern` has.
const MAX_DASHES: usize = 16;

/// A place in a style's text: bytes `start` to `end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    start: u32,
    end: u32,
}

/// A value a style holds, typed by its key's [`Ty`].
#[derive(Clone, Copy, Debug, PartialEq)]
enum Val {
    Num(f64),
    Flag(bool),
    /// Text: a place in the style's own text.
    Text(Span),
    /// Text of the stylesheet's.
    Static(&'static str),
    Colour(Spec),
}

/// A value of a key, as a [`Style`] gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value<'a> {
    /// A number (S-R5), finite and within the read's coordinate range.
    Num(f64),
    /// A flag.
    Flag(bool),
    /// Text, as written, never empty.
    Text(&'a str),
    /// A colour or a colour keyword, not yet resolved against the cell and its parent ([`Style::paints`]).
    Colour(Spec),
}

/// A style resolved: the keys the importer reads that the cell's style, its kind's defaults and its named styles set, in the order of [`Key`]. A key that is not here has no value
/// of its own, and the typed reads give the built-in one (S-R9).
#[derive(Debug, PartialEq)]
pub struct Style {
    source: Arc<str>,
    vals: Box<[(Key, Val)]>,
}

/// The four flags of `fontStyle` (S-R22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontStyle {
    /// Bit 1.
    pub bold: bool,
    /// Bit 2.
    pub italic: bool,
    /// Bit 4.
    pub underline: bool,
    /// Bit 8.
    pub strike: bool,
}

/// The margins of a label in px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Margins {
    /// Above the text.
    pub top: f64,
    /// Right of it.
    pub right: f64,
    /// Below it.
    pub bottom: f64,
    /// Left of it.
    pub left: f64,
}

/// What kind of outline a corner is rounded on (S-R19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corners {
    /// A rectangle-like shape (`rectangle`, `label`, `process` and kin): `arcSize` is a share of the shorter side, 15 unless set.
    Box,
    /// A polygon or a shape with curved sides: `arcSize` / 2 px, 20 unless set, so 10.
    Polygon,
}

/// The radius of a rounded corner (S-R19). The consumer holds it to half of each side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Radius {
    /// A share of the shorter side, 0 to 50 (percent).
    Percent(f64),
    /// A length in px.
    Px(f64),
}

/// What a cell's parent is, for the colour keywords that name it (S-R17).
#[derive(Clone, Copy, Debug)]
pub enum Parent<'a> {
    /// A layer: the parent keywords give `default`.
    Layer,
    /// Another cell, with the colours it resolved to.
    Cell(&'a Paints),
}

impl Style {
    fn val(&self, key: Key) -> Option<&Val> {
        let i = self.vals.binary_search_by_key(&key, |(k, _)| *k).ok()?;
        self.vals.get(i).map(|(_, v)| v)
    }

    fn view<'a>(&'a self, val: &'a Val) -> Option<Value<'a>> {
        Some(match val {
            Val::Num(n) => Value::Num(*n),
            Val::Flag(f) => Value::Flag(*f),
            Val::Colour(spec) => Value::Colour(*spec),
            Val::Static(text) => Value::Text(text),
            Val::Text(span) => Value::Text(self.source.get(span.start as usize..span.end as usize)?),
        })
    }

    /// The value the style sets for `key`, if it sets one.
    pub fn get(&self, key: Key) -> Option<Value<'_>> {
        self.val(key).and_then(|val| self.view(val))
    }

    /// Whether the style sets `key` (a key a `none` took away, and a bad value, are not set).
    pub fn is_set(&self, key: Key) -> bool {
        self.val(key).is_some()
    }

    /// Every key the style sets, with its value, in the order of [`Key`].
    pub fn entries(&self) -> impl Iterator<Item = (Key, Value<'_>)> {
        self.vals.iter().filter_map(|(key, val)| Some((*key, self.view(val)?)))
    }

    /// The value the style's own text gives the key `name`, as written: the last pair of that name. `None` for a key it does not name, or gives `none` or nothing. For the parameters of a
    /// library shape's own drawing (`dy`, `notch`), of which the reader keeps no [`Key`] (they are counted among the ignored keys). A walk of the text, so ask once for each cell.
    pub fn own_value(&self, name: &str) -> Option<&str> {
        self.written_value(name).filter(|value| *value != "none")
    }

    /// [`Style::own_value`] for a key whose `none` is a word of its own (a BPMN shape's `outline=none`): `None` only for a key the style does not name, or gives nothing.
    pub fn written_value(&self, name: &str) -> Option<&str> {
        let mut found = None;
        for piece in grammar::pieces(&self.source) {
            if let Some((key, value)) = piece.pair()
                && key == name
            {
                found = Some(value);
            }
        }
        found.filter(|value| !value.is_empty())
    }

    /// The text of a key that holds text, or `None`.
    pub fn text(&self, key: Key) -> Option<&str> {
        match self.get(key)? {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The number of a key that holds a number: the style's, or the built-in value of S-R9 when the style sets none (`None` for a key with no built-in value).
    pub fn num(&self, key: Key) -> Option<f64> {
        match self.get(key) {
            Some(Value::Num(n)) => Some(n),
            Some(_) => None,
            None => match key.ty() {
                Ty::Num(default) => default,
                _ => None,
            },
        }
    }

    /// The flips a group of this style has, from left to right and from top to bottom: they are in its outline and its points, as it holds no flip cell. Of a shape that is
    /// no `group` they are its own frame's, and this gives none.
    pub(crate) fn group_flip(&self, group: bool) -> (bool, bool) {
        if group { (self.flag(Key::FlipH), self.flag(Key::FlipV)) } else { (false, false) }
    }

    /// The flag of a key that holds a flag: the style's, or the built-in value (on for the keys that are on unless a style turns them off).
    pub fn flag(&self, key: Key) -> bool {
        match self.get(key) {
            Some(Value::Flag(f)) => f,
            Some(_) => false,
            None => matches!(key.ty(), Ty::Flag(true)),
        }
    }

    /// `html=1`: the label is HTML. Off unless set (S-R9).
    pub fn html(&self) -> bool {
        self.flag(Key::Html)
    }

    /// `strokeWidth` in px: 1 unless set (S-R9).
    pub fn stroke_width(&self) -> f64 {
        self.num(Key::StrokeWidth).unwrap_or(1.0)
    }

    /// `fontFamily`: the family or the comma list of families the style names, as written, or **`Arial,Helvetica`** when it names none (S-R9: `DEFAULT_FONTFAMILY`, which a label
    /// takes when its style names no family; the vector V18). The default style gives `Helvetica` where it reaches, so this is the family of a style that starts with `;` and of a key
    /// that `none` or an empty value took away.
    pub fn font_family(&self) -> &str {
        self.text(Key::FontFamily).unwrap_or(DEFAULT_FONT_FAMILY)
    }

    /// `fontSize` in px, held to 1 to 500 (E6 of the mapping spec); 11 unless set.
    pub fn font_size(&self) -> f64 {
        self.num(Key::FontSize).unwrap_or(11.0).clamp(1.0, 500.0)
    }

    /// An opacity key, 0 to 100, as a share 0 to 1: 1 unless set (S-R9).
    fn share(&self, key: Key) -> f64 {
        self.num(key).unwrap_or(100.0).clamp(0.0, 100.0) / 100.0
    }

    /// `opacity`, 0 to 1.
    pub fn opacity(&self) -> f64 {
        self.share(Key::Opacity)
    }

    /// `fillOpacity`, 0 to 1.
    pub fn fill_opacity(&self) -> f64 {
        self.share(Key::FillOpacity)
    }

    /// `strokeOpacity`, 0 to 1.
    pub fn stroke_opacity(&self) -> f64 {
        self.share(Key::StrokeOpacity)
    }

    /// `textOpacity`, 0 to 1.
    pub fn text_opacity(&self) -> f64 {
        self.share(Key::TextOpacity)
    }

    /// `rotation`, degrees clockwise: 0 unless set.
    pub fn rotation(&self) -> f64 {
        self.num(Key::Rotation).unwrap_or(0.0)
    }

    /// A connector's text takes its child's rotation even when the child inherits the edge's formatting.
    pub(crate) fn connector_label_style<'a>(&'a self, child: Option<&'a Self>) -> (&'a Self, f64) {
        let formatting = child.filter(|s| !s.flag(Key::InheritText)).unwrap_or(self);
        (formatting, child.map_or(0.0, Self::rotation))
    }

    /// A separate plain label without an authored rotation follows its parent's frame.
    pub(crate) fn label_shape_rotation(&self, vertex: bool, parent_rotation: f64) -> f64 {
        if vertex || self.is_set(Key::Rotation) { self.rotation() } else { parent_rotation }
    }

    /// `fontStyle`'s four flags (S-R22).
    pub fn font_style(&self) -> FontStyle {
        let n = self.num(Key::FontStyle).unwrap_or(0.0);
        // A fraction is cut to its whole part and a negative number has no bits set (the census holds only 0 to 5).
        let bits = if (0.0..=f64::from(u32::MAX)).contains(&n) { n as u32 } else { 0 };
        let (bold, italic, underline, strike) = font_style_bits(bits);
        FontStyle { bold, italic, underline, strike }
    }

    /// `align` (S-R22): centred unless set.
    pub fn align(&self) -> HAlign {
        HAlign::of(self.text(Key::Align), HAlign::Center)
    }

    /// `verticalAlign` (S-R22): the middle unless set.
    pub fn vertical_align(&self) -> VAlign {
        VAlign::of(self.text(Key::VerticalAlign), VAlign::Middle)
    }

    /// `labelPosition` (S-R22): the centre of the shape unless set.
    pub fn label_position(&self) -> HAlign {
        HAlign::of(self.text(Key::LabelPosition), HAlign::Center)
    }

    /// `verticalLabelPosition` (S-R22): the middle of the shape unless set.
    pub fn vertical_label_position(&self) -> VAlign {
        VAlign::of(self.text(Key::VerticalLabelPosition), VAlign::Middle)
    }

    /// `imageAlign` (S-R35): left unless set, as the `label` style has it.
    pub fn image_align(&self) -> HAlign {
        HAlign::of(self.text(Key::ImageAlign), HAlign::Left)
    }

    /// `imageVerticalAlign` (S-R35): the middle unless set.
    pub fn image_vertical_align(&self) -> VAlign {
        VAlign::of(self.text(Key::ImageVerticalAlign), VAlign::Middle)
    }

    /// `textDirection` (S-R40): the direction of the label's paragraphs, left to right unless the style says `rtl`.
    pub fn text_direction(&self) -> TextDirection {
        TextDirection::of(self.text(Key::TextDirection))
    }

    /// `direction` (S-R20): east unless set.
    pub fn direction(&self) -> Direction {
        Direction::of(self.text(Key::Direction), Direction::East)
    }

    /// `gradientDirection` (S-R18): south unless set.
    pub fn gradient_direction(&self) -> Direction {
        Direction::of(self.text(Key::GradientDirection), Direction::South)
    }

    /// Whether the label wraps: `whiteSpace=wrap`, and nothing else wraps (S-R22).
    pub fn wraps(&self) -> bool {
        self.text(Key::WhiteSpace) == Some("wrap")
    }

    /// The label's margins in px, each side's own plus `spacing` (S-R22).
    pub fn margins(&self) -> Margins {
        let spacing = self.num(Key::Spacing).unwrap_or(2.0);
        let side = |key: Key| spacing + self.num(key).unwrap_or(0.0);
        Margins { top: side(Key::SpacingTop), right: side(Key::SpacingRight), bottom: side(Key::SpacingBottom), left: side(Key::SpacingLeft) }
    }

    /// The corner a shape of `corners` has (S-R19): `None` unless `rounded=1`.
    pub fn corner(&self, corners: Corners) -> Option<Radius> {
        if !self.flag(Key::Rounded) {
            return None;
        }
        let arc = self.num(Key::ArcSize);
        Some(match corners {
            Corners::Box if self.flag(Key::AbsoluteArcSize) => Radius::Px(arc.unwrap_or(15.0).max(0.0) / 2.0),
            Corners::Box => Radius::Percent(arc.unwrap_or(15.0).clamp(0.0, 50.0)),
            Corners::Polygon => Radius::Px(arc.unwrap_or(20.0).max(0.0) / 2.0),
        })
    }

    /// The radius in px of the bends of a connector (S-R19): `None` unless `rounded=1`, which a connector has by default; `arcSize` / 2, 10 px unless set.
    pub fn bend_radius(&self) -> Option<f64> {
        self.flag(Key::Rounded).then(|| self.num(Key::ArcSize).unwrap_or(20.0).max(0.0) / 2.0)
    }

    /// The size in px of the mark at a connector's start (`start`) or end (S-R29): 6 unless set.
    pub fn marker_size(&self, start: bool) -> f64 {
        self.num(if start { Key::StartSize } else { Key::EndSize }).unwrap_or(6.0)
    }

    /// The height of a swimlane's header in px: `startSize`, and 40 when the style sets none (S-R9; the `swimlane` named style sets 23).
    pub fn header_size(&self) -> f64 {
        self.num(Key::StartSize).unwrap_or(40.0)
    }

    /// `dashPattern` (S-R18): at most 16 lengths, in multiples of the line width. `None` when the style has none or any part is not a number of 0 or more.
    pub fn dash_pattern(&self) -> Option<Vec<f64>> {
        let text = self.text(Key::DashPattern)?;
        let mut out = Vec::new();
        for part in text.split(|c: char| c.is_ascii_whitespace()).filter(|p| !p.is_empty()) {
            if out.len() == MAX_DASHES {
                return None;
            }
            out.push(keys::parse_decimal(part).filter(|n| *n >= 0.0)?);
        }
        (!out.is_empty()).then_some(out)
    }

    /// The colours of the cell, with the keywords resolved against the cell and its `parent` (S-R17).
    ///
    /// `default` is the light-mode colour of the key (S-R7). `inherit` is the parent's colour for the same key, `parentFillColor` and `parentStrokeColor` the parent's fill and line; on
    /// a cell whose parent is a layer they all give `default`. `fillColor` and `strokeColor` are the cell's own fill and line. **One level and never a loop**: a key whose keyword
    /// names a key that is itself one of those two keywords reads as `default`. A key that is not set, or that a `none` took away, has no colour.
    pub fn paints(&self, parent: Parent<'_>) -> Paints {
        // The keyword names the parent, and a layer is a parent with nothing to name: `default` of the key the keyword is set on.
        let from_parent = |key: Key, named: Key| match parent {
            Parent::Layer => Some(colour::default_colour(key)),
            Parent::Cell(paints) => paints.of(named),
        };
        let mut out = [None; PAINT_KEYS.len()];
        let mut own: [Option<Spec>; PAINT_KEYS.len()] = [None; PAINT_KEYS.len()];
        // First, every key that does not name another of the cell's own: a colour, `default`, and the parent's.
        for ((key, slot), pending) in PAINT_KEYS.iter().zip(out.iter_mut()).zip(own.iter_mut()) {
            let Some(Value::Colour(spec)) = self.get(*key) else { continue };
            *slot = match spec {
                Spec::Colour(colour) => Some(colour),
                Spec::Default => Some(colour::default_colour(*key)),
                Spec::Inherit => from_parent(*key, *key),
                Spec::ParentFill => from_parent(*key, Key::FillColor),
                Spec::ParentStroke => from_parent(*key, Key::StrokeColor),
                Spec::Fill | Spec::Stroke => {
                    *pending = Some(spec);
                    None
                }
            };
        }
        // Then the keys that name the cell's own fill or line, which are read from the first pass and never from each other: one level.
        let [fill_own, stroke_own, ..] = own;
        let [direct_fill, direct_stroke, ..] = out;
        for ((key, slot), pending) in PAINT_KEYS.iter().zip(out.iter_mut()).zip(own) {
            let Some(spec) = pending else { continue };
            let (named, named_own) = if spec == Spec::Fill { (direct_fill, fill_own) } else { (direct_stroke, stroke_own) };
            *slot = if named_own.is_some() { Some(colour::default_colour(*key)) } else { named };
        }
        let [fill, stroke, font, gradient, label_background, swimlane_fill, label_border] = out;
        Paints { fill, stroke, font, gradient, label_background, swimlane_fill, label_border }
    }
}

/// `fontStyle`'s bits (S-R22): bold 1, italic 2, underline 4, strikethrough 8, whatever the other bits are.
pub fn font_style_bits(v: u32) -> (bool, bool, bool, bool) {
    (v & 1 != 0, v & 2 != 0, v & 4 != 0, v & 8 != 0)
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/mxfile/src/style/label_rotation_proofs.rs"]
mod label_rotation_proofs;
