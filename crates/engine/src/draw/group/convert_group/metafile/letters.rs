//! The text of a metafile picture as labels: the size, the place, the turn and the room of a run, laid out in the faces the drawing is set in.

mod setter;

pub(super) use setter::Setter;

use std::rc::Rc;

use diacraft_container::xml::xml_char;
use diacraft_metafile as mf;
use diacraft_svg::read::NoteKind;
use diacraft_svg::shapes::{Alt, Anchor, Axes, Colour, Ink, Item, Measured, PX_PER_IN, Paint, Run, ShapeItem, TextItem, TextLine};
use diacraft_text::Laid;
use kurbo::{Affine, BezPath, Point, Rect, Vec2};

use super::Map;
use super::notes::{Notes, Said};

/// How far a letter's width and height, as the picture stretches them, may be from one another, and how far from square, and still be the font's own. The size of a picture's frame in whole
/// millimetres makes a hundredth or two of it.
const STRETCHED: f64 = 0.03;
/// Room past the width a run is laid out at, in inches of paper, so that a width worked out again by the text block's own formula is no wider than the box.
const ROOM: f64 = 1.0e-4;

/// A run set in its font. Lengths in ems are of its own size; vectors and points are the picture's.
pub(super) struct Set {
    text: String,
    family: Option<Rc<str>>,
    flags: Flags,
    colour: Colour,
    background: Option<Colour>,
    /// What one em along the baseline is, and one em up from it.
    right: Vec2,
    up: Vec2,
    /// The reference point on the baseline, and the side of the run it is on.
    at: Point,
    anchor: Anchor,
    /// The start of the run on the baseline.
    start: Point,
    /// How wide the font sets it, where its last letter starts in the picture and how wide that letter is, in ems.
    width: f64,
    last: f64,
    last_width: f64,
    ascent: f64,
    descent: f64,
    moved: bool,
    laid: Laid,
}

#[derive(Clone, Copy)]
struct Flags {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
}

impl Set {
    /// Whether the run is more than the band behind it.
    fn has_letters(&self) -> bool {
        self.flags.underline || self.flags.strike || self.text.chars().any(|c| !c.is_whitespace())
    }

    /// How far the run reaches, in ems: as the font sets it, or as the picture does.
    fn reach(&self) -> f64 {
        self.width.max(self.last + self.last_width)
    }

    /// The box of the line, in ems from its start.
    fn band(&self) -> Rect {
        Rect::new(0.0, -self.descent, self.reach(), self.ascent)
    }

    /// A box in ems as the picture has it.
    fn quad(&self, r: Rect) -> BezPath {
        let at = |x: f64, y: f64| self.start + self.right * x + self.up * y;
        let mut path = BezPath::new();
        path.move_to(at(r.x0, r.y0));
        path.line_to(at(r.x1, r.y0));
        path.line_to(at(r.x1, r.y1));
        path.line_to(at(r.x0, r.y1));
        path.close_path();
        path
    }

    /// The box of the line in the picture.
    pub fn room(&self) -> Rect {
        self.quad(self.band()).control_box()
    }

    /// The run as items of the maker of shapes: the band behind it, when it has one, and its label.
    pub fn items(&self, map: &Map, notes: &mut Notes) -> Vec<Item> {
        let (right, up) = (map.vector(self.right), map.vector(self.up));
        let (wide, high) = (right.hypot(), right.cross(up).abs() / right.hypot());
        let skewed = right.dot(up).abs() > STRETCHED * wide * up.hypot();
        let mirrored = right.cross(up) > 0.0;
        if self.has_letters() && ((wide - high).abs() > STRETCHED * wide.max(high) || skewed || mirrored) {
            notes.add(Said::Reader(NoteKind::TextTransform));
        }
        if self.has_letters() && self.moved {
            notes.add(Said::Reader(NoteKind::LetterPositions));
        }
        let axes = Axes { x: right, mirrored };
        let mut out = Vec::with_capacity(2);
        if let Some(background) = self.background {
            // The band ends where the picture's letters do.
            let end = if self.last > 0.0 { self.last + self.last_width } else { self.width };
            let path = map.affine() * self.quad(Rect { x1: end, ..self.band() });
            let paint = Paint { fill: Some(Ink::Solid(background)), line: None };
            out.push(Item::Shape(Box::new(ShapeItem { path, ellipse: None, axes, paint, alt: Alt::default() })));
        }
        if self.has_letters() {
            // The em's height on paper, square to the baseline.
            let size = self.right.cross(self.up).abs() / self.right.hypot() * map.lengths;
            let reach = if self.last > 0.0 { self.last * wide + self.last_width * size * map.scale } else { 0.0 };
            let width = (self.width * size * map.scale).max(reach) + ROOM * PX_PER_IN * map.scale;
            let run = Run {
                text: self.text.clone(),
                family: self.family.clone(),
                size,
                bold: self.flags.bold,
                italic: self.flags.italic,
                underline: self.flags.underline,
                strike: self.flags.strike,
                colour: self.colour,
            };
            out.push(Item::Text(Box::new(TextItem {
                lines: vec![TextLine { runs: vec![run], below: 0.0 }],
                anchor: self.anchor,
                origin: map.affine() * self.at,
                axes,
                right_to_left: false,
                letters: None,
                measured: Some(Measured { width, scale: map.scale }),
                alt: Alt::default(),
            })));
        }
        out
    }
}

impl Map {
    /// The map as one of the plane.
    pub(super) fn affine(&self) -> Affine {
        Affine::scale_non_uniform(self.x, self.y)
    }

    pub(super) fn vector(&self, v: Vec2) -> Vec2 {
        Vec2::new(v.x * self.x, v.y * self.y)
    }
}

/// Whether a letter goes into a label: one a file can hold, that ends no line.
fn kept(c: char) -> bool {
    !c.is_control() && xml_char(c) && !matches!(c, '\u{2028}' | '\u{2029}')
}

/// The text of a run, with where the picture puts each letter when it says.
fn letters(t: &mf::TextItem) -> (String, Option<Vec<[f64; 2]>>) {
    match &t.placement {
        mf::Placement::Origins(at) => {
            let (text, at) = t.text.chars().zip(at).filter(|(c, _)| kept(*c)).map(|(c, p)| (c, *p)).unzip::<_, _, String, Vec<_>>();
            (text, Some(at))
        }
        mf::Placement::Flow { .. } => (t.text.chars().filter(|c| kept(*c)).collect(), None),
    }
}
