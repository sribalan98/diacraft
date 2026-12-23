//! The look of a node.

mod outline;

pub use outline::Outline;

use diacraft_color::Rgba;

use super::known::{Object, note_unread};
use super::{Letters, Line, letters, line, measure, paint};
use crate::colour::Paint;
use crate::graph::{Graph, Node};
use crate::label::{self, Form, Label, Names};
use crate::limits::MAX_INCHES;
use crate::notes::{Notes, class};
use crate::style;
use crate::value::{Point, boolean, point};

/// Least width and height, in inches, and what they are when the file does not say.
const LEAST: (f64, f64) = (0.01, 0.02);
const USUAL: (f64, f64) = (0.75, 0.5);

/// The size of a point the file gives none, in inches.
const POINT_SIZE: f64 = 0.05;

/// The space between a label and its node's outline, across and up and down, in inches.
pub const LABEL_SPACE: (f64, f64) = (0.11, 0.055);

/// The fill of a node whose file says it is filled and not with what.
const USUAL_FILL: Rgba = Rgba::rgb(0xD3, 0xD3, 0xD3);

/// Where a label stands in a node taller than it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VAlign {
    Top,
    Middle,
    Bottom,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeLook {
    pub outline: Outline,
    pub line: Line,
    /// `None` for a node that is not filled.
    pub fill: Option<Rgba>,
    /// Whether the corners of a box are round.
    pub rounded: bool,
    /// Whether the node is there and nothing of it shows.
    pub hidden: bool,
    pub label: Label,
    pub letters: Letters,
    pub valign: VAlign,
    /// Width and height in inches, as the file says them.
    pub size: (f64, f64),
    /// The space round the label, across and up and down, that a node grows to; `None` for a node that keeps its size.
    grows: Option<(f64, f64)>,
    /// Whether the two sides are one length.
    regular: bool,
}

/// What a shape's name says.
struct Kind {
    outline: Outline,
    bare: bool,
    regular: bool,
    record: bool,
    rounded: bool,
    point: bool,
}

impl NodeLook {
    /// The look of `node`. `placed` says whether the file carries a layout, whose sizes are final.
    pub fn read(graph: &Graph, node: &Node, placed: bool, notes: &mut Notes) -> NodeLook {
        let attributes = &node.attributes;
        note_unread(attributes, Object::Node, notes);
        let name = attributes.text("shape").unwrap_or("ellipse");
        let kind = kind(name, notes);
        let style = style::read(attributes.text("style").unwrap_or_default(), notes);
        let colour = paint(attributes, "color", notes);
        let mut line = line(attributes, colour, &style, notes);
        let outlines = measure(attributes, "peripheries", (0.0, f64::MAX), notes);
        if outlines.is_some_and(|count| count >= 2.0) {
            notes.add(class::SHAPE_APPROXIMATED, name);
        }
        if kind.bare || outlines.is_some_and(|count| count < 1.0) {
            line.dash = None;
        }
        let filled = (style.filled || kind.point) && !style.hidden;
        let fill = filled.then(|| paint(attributes, "fillcolor", notes).or(colour)).map(|paint| match paint {
            Some(Paint::Colour(colour)) => Some(colour),
            Some(Paint::Nothing) => None,
            None => Some(if kind.point { Rgba::BLACK } else { USUAL_FILL }),
        });
        let width = measure(attributes, "width", (LEAST.0, MAX_INCHES), notes);
        let height = measure(attributes, "height", (LEAST.1, MAX_INCHES), notes);
        let usual = match name {
            "point" if !placed => (POINT_SIZE, POINT_SIZE),
            "plain" if !placed => LEAST,
            _ => USUAL,
        };
        let keeps_size = placed || kind.point || fixed_size(attributes.text("fixedsize"), notes);
        let regular = kind.regular || attributes.text("regular").and_then(boolean) == Some(true);
        NodeLook {
            outline: kind.outline,
            line,
            fill: fill.flatten(),
            rounded: rounded(kind.outline, style.rounded || kind.rounded, notes),
            hidden: style.hidden,
            label: if kind.point { Label::default() } else { node_label(graph, node, kind.record, notes) },
            letters: letters(attributes, notes),
            valign: valign(attributes.text("labelloc"), notes),
            size: if placed { (width.unwrap_or(usual.0), height.unwrap_or(usual.1)) } else { size((width, height), regular, usual) },
            grows: (!keeps_size).then_some(if name == "plain" { (0.0, 0.0) } else { LABEL_SPACE }),
            regular,
        }
    }

    /// Whether the node may be larger than the file says, to hold its label: then [`NodeLook::grown`] needs the size of the label.
    pub fn grows(&self) -> bool {
        self.grows.is_some() && !self.label.paragraphs.is_empty()
    }

    /// The size of the node round a label of `label` inches.
    pub fn grown(&self, label: (f64, f64)) -> (f64, f64) {
        let Some(space) = self.grows else { return self.size };
        let times = self.outline.times_what_it_holds();
        let width = self.size.0.max((label.0 + 2.0 * space.0) * times);
        let height = self.size.1.max((label.1 + 2.0 * space.1) * times);
        if self.regular { (width.max(height), width.max(height)) } else { (width, height) }
    }

    /// The ports of the node whose names are compass points, for [`super::EdgeLook::read`].
    pub fn ports(&self) -> &[&'static str] {
        &self.label.ports
    }
}

/// The outline of the shape called `name`. One DiaCraft draws a stand-in for is counted.
fn kind(name: &str, notes: &mut Notes) -> Kind {
    let plain = Kind { outline: Outline::Box, bare: false, regular: false, record: false, rounded: false, point: false };
    let round = Kind { outline: Outline::Ellipse, ..plain };
    match name {
        "ellipse" | "oval" => round,
        "circle" => Kind { regular: true, ..round },
        "point" => Kind { regular: true, point: true, ..round },
        "box" | "rect" | "rectangle" => plain,
        "square" => Kind { regular: true, ..plain },
        "diamond" => Kind { outline: Outline::Diamond, ..plain },
        "plaintext" | "none" | "plain" => Kind { bare: true, ..plain },
        "record" => Kind { record: true, ..plain },
        "Mrecord" => Kind { record: true, rounded: true, ..plain },
        // The lines across their corners are lost.
        "Msquare" | "Mdiamond" | "Mcircle" => {
            notes.add(class::STYLE_UNSUPPORTED, name);
            match name {
                "Msquare" => Kind { regular: true, ..plain },
                "Mcircle" => Kind { regular: true, ..round },
                _ => Kind { outline: Outline::Diamond, ..plain },
            }
        }
        _ => {
            notes.add(class::SHAPE_APPROXIMATED, name);
            if name == "doublecircle" { Kind { regular: true, ..round } } else { plain }
        }
    }
}

/// The size of a node whose width and height are `width` and `height` where the file says them.
fn size((width, height): (Option<f64>, Option<f64>), regular: bool, usual: (f64, f64)) -> (f64, f64) {
    if !regular {
        return (width.unwrap_or(usual.0), height.unwrap_or(usual.1));
    }
    let side = match (width, height) {
        (Some(width), Some(height)) => width.max(height),
        (Some(side), None) | (None, Some(side)) => side,
        (None, None) => usual.0.min(usual.1),
    };
    (side, side)
}

/// Whether the corners of `outline` are rounded when the file asks for it. Only a box's are: a rounding cuts the two sharp points of a diamond far back from where its connectors
/// end, so it keeps them and is counted, and an ellipse has no corner to lose.
fn rounded(outline: Outline, asked: bool, notes: &mut Notes) -> bool {
    if asked && outline == Outline::Diamond {
        notes.add(class::STYLE_UNSUPPORTED, "rounded");
    }
    asked && outline == Outline::Box
}

/// Where a file that carries a layout puts the centre of `node`.
pub(super) fn place(node: &Node) -> Option<Point> {
    node.attributes.text("pos").and_then(point)
}

fn fixed_size(text: Option<&str>, notes: &mut Notes) -> bool {
    match text {
        None => false,
        Some("shape") => true,
        Some(text) => boolean(text).unwrap_or_else(|| {
            notes.invalid("fixedsize", text);
            false
        }),
    }
}

fn valign(text: Option<&str>, notes: &mut Notes) -> VAlign {
    match text {
        Some("t") => VAlign::Top,
        Some("b") => VAlign::Bottom,
        None | Some("c") => VAlign::Middle,
        Some(text) => {
            notes.invalid("labelloc", text);
            VAlign::Middle
        }
    }
}

/// The label of `node`: its own, or its name.
fn node_label(graph: &Graph, node: &Node, record: bool, notes: &mut Notes) -> Label {
    let names = Names { graph: &graph.name, node: &node.name, ..Names::default() };
    // `\N` alone is what a node with no label has, and what a layout writes for it.
    let label = match node.attributes.written("label").filter(|value| value.html || value.text.as_ref() != "\\N") {
        Some(value) if record => label::read_record(value, &names),
        Some(value) => label::read(value, &names),
        None => Label { form: if record { Form::Record } else { Form::Plain }, ..label::read_name(&node.name) },
    };
    note_label(&label, &node.name, notes);
    label
}

/// Counts what is lost of the label of the object called `owner`.
pub(super) fn note_label(label: &Label, owner: &str, notes: &mut Notes) {
    match label.form {
        Form::Plain => {}
        Form::Record => notes.add(class::LABEL_RECORD_AS_TEXT, owner),
        Form::Html => notes.add(class::LABEL_HTML_AS_TEXT, owner),
    }
    if label.cut {
        notes.add(class::LABEL_CUT, owner);
    }
    if label.pictures > 0 {
        notes.add(class::EXTERNAL_IGNORED, "IMG");
        notes.count(class::EXTERNAL_IGNORED, label.pictures - 1);
    }
}
