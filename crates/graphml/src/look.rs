//! How a node or an edge is drawn: the elements of the look's namespace inside its `data`.

mod edge;
mod node;

use diacraft_color::Rgba;
use diacraft_container::xml::El;

use crate::label::checked_colour;
use crate::limits::MAX_SIZE;
use crate::notes::Notes;
use crate::ns::At;
use crate::outline::Outline;
use crate::value::{coordinate, flag, real, trimmed};

pub(crate) use edge::read as read_edge;
pub(crate) use node::{Group, read as read_node};

/// The box of a node in the file's units, y down: its upper left corner, its width and its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The dashes of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dash {
    #[default]
    Solid,
    Dashed,
    Dotted,
    DashedDotted,
}

/// A line: its colour, its dashes, or `None` for no line, and its width in the file's units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub colour: Rgba,
    pub dash: Option<Dash>,
    pub width: f64,
}

/// The look of a node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeLook {
    /// `None` when the file gives the node no place.
    pub geometry: Option<Geometry>,
    pub outline: Outline,
    /// `None` for a node with no fill.
    pub fill: Option<Rgba>,
    pub line: Line,
}

/// The path of an edge: where it starts and ends, from the centres of its two nodes, and the points between, which are places of the plane. y is down.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    pub source: Point,
    pub target: Point,
    pub points: Vec<Point>,
}

/// The look of an edge.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeLook {
    pub path: Option<Path>,
    pub line: Line,
    /// The marks at the source and the target, as the model numbers them. `None` when the file says nothing of them.
    pub marks: Option<(u8, u8)>,
}

/// A point of the plane in the file's units.
pub type Point = (f64, f64);

impl Line {
    /// The line of an outline or an edge the file says nothing of.
    const USUAL: Line = Line { colour: Rgba::BLACK, dash: Some(Dash::Solid), width: 1.0 };
}

/// The line `el` describes.
fn line(el: &At<'_>, notes: &mut Notes) -> Line {
    let dash = match el.attr("type") {
        None | Some("line") => Dash::Solid,
        Some("dashed") => Dash::Dashed,
        Some("dotted") => Dash::Dotted,
        Some("dashed_dotted") => Dash::DashedDotted,
        Some(name) => {
            notes.invalid("type", name);
            Dash::Solid
        }
    };
    let width = el.attr("width").map_or(Some(Line::USUAL.width), |text| {
        let width = real(trimmed(text)).filter(|width| (0.0..=MAX_SIZE).contains(width));
        if width.is_none() {
            notes.invalid("width", text);
        }
        width
    });
    let width = width.unwrap_or(Line::USUAL.width);
    let shown = width > 0.0 && el.attr("hasColor").and_then(flag) != Some(false);
    let colour = el.attr("color").filter(|_| shown).and_then(|text| checked_colour("color", text, notes));
    Line { colour: colour.unwrap_or(Line::USUAL.colour), dash: shown.then_some(dash), width }
}

/// The coordinate attribute `name` of `el`. One that is no number in reach is counted.
fn measure(el: &El, name: &str, notes: &mut Notes) -> Option<f64> {
    let text = el.attr(name)?;
    let found = coordinate(text);
    if found.is_none() {
        notes.invalid(name, text);
    }
    found
}

/// What element `el` is called in a note: the type its program registered it by, else its own name.
fn kind<'a>(el: &At<'a>) -> &'a str {
    el.attr("configuration").filter(|name| !name.is_empty()).unwrap_or(el.name())
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/graphml/src/look/tests.rs"]
mod tests;
