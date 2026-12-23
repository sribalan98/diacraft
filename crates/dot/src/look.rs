//! What a graph's attributes say of its drawing, in plain values: the look of each node and edge, and how the whole is laid out.
//!
//! [`GraphLook::read`] comes first, then [`NodeLook::read`] for each node and [`EdgeLook::read`] for each edge. What cannot be kept is counted in the [`Notes`] each is given.

mod edge;
mod graph;
mod known;
mod node;

pub use edge::{EdgeLook, EndLook, Glue};
pub use graph::{Direction, FileLayout, GraphLook, Routes};
pub use node::{LABEL_SPACE, NodeLook, Outline, VAlign};

use crate::colour::{self, Paint, Scheme};
use crate::font::{self, Font};
use crate::graph::Attributes;
use crate::limits::MAX_POINT_SIZE;
use crate::notes::{Notes, class};
use crate::style::{Dash, Style};
use crate::value::number;
use diacraft_color::Rgba;

/// The weight of a line the file says nothing of, in points.
const USUAL_WEIGHT: f64 = 1.0;

/// The size of text the file says nothing of, in points.
const USUAL_SIZE: f64 = 14.0;

/// A line: its colour, its dashes, or `None` for no line, and its weight in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub colour: Rgba,
    pub dash: Option<Dash>,
    pub weight: f64,
}

/// How the text of a label is set. A colour with no opacity is text that does not show.
#[derive(Clone, Debug, PartialEq)]
pub struct Letters {
    pub font: Font,
    /// In points.
    pub size: f64,
    pub colour: Rgba,
}

/// The number attribute `name` holds, from `least` up: a smaller one is raised to it. `None` when it is not set, or is no number or one past `most`, which is counted.
fn measure(attributes: &Attributes, name: &str, (least, most): (f64, f64), notes: &mut Notes) -> Option<f64> {
    let text = attributes.text(name)?;
    let found = number(text).filter(|value| *value <= most);
    if found.is_none() {
        notes.invalid(name, text);
    }
    found.map(|value| value.max(least))
}

/// What colour attribute `name` paints. `None` when it is not set, or is no colour DiaCraft knows, which is counted.
fn paint(attributes: &Attributes, name: &str, notes: &mut Notes) -> Option<Paint> {
    let text = attributes.text(name)?;
    let scheme = Scheme::of(attributes.text("colorscheme"));
    match colour::read(text, scheme) {
        Some((paint, is_list)) => {
            if is_list {
                notes.add(class::COLOUR_LIST_APPROXIMATED, text);
            }
            Some(paint)
        }
        None => {
            notes.add(class::COLOUR_UNKNOWN, text);
            None
        }
    }
}

/// The line of a node's outline or an edge.
fn line(attributes: &Attributes, colour: Option<Paint>, style: &Style, notes: &mut Notes) -> Line {
    let weight = measure(attributes, "penwidth", (0.0, MAX_POINT_SIZE), notes)
        .or(style.weight.map(|weight| weight.min(MAX_POINT_SIZE)))
        .unwrap_or(USUAL_WEIGHT);
    let shown = weight > 0.0 && colour != Some(Paint::Nothing) && !style.hidden;
    let colour = if let Some(Paint::Colour(colour)) = colour { colour } else { Rgba::BLACK };
    Line { colour, dash: shown.then_some(style.dash), weight }
}

fn letters(attributes: &Attributes, notes: &mut Notes) -> Letters {
    let font = attributes.text("fontname").and_then(|name| {
        let font = font::read(name);
        if font.is_none() {
            notes.invalid("fontname", name);
        }
        font
    });
    let colour = match paint(attributes, "fontcolor", notes) {
        Some(Paint::Colour(colour)) => colour,
        Some(Paint::Nothing) => Rgba::BLACK.with_alpha(0),
        None => Rgba::BLACK,
    };
    Letters {
        font: font.unwrap_or_else(Font::times),
        size: measure(attributes, "fontsize", (1.0, MAX_POINT_SIZE), notes).unwrap_or(USUAL_SIZE),
        colour,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/look/tests.rs"]
mod tests;
