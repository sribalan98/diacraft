//! How a graph is laid out, and what of the whole graph is not drawn.

mod file_layout;

pub use file_layout::FileLayout;

use super::known::{Object, note_subgraphs, note_unread};
use super::measure;
use super::node::place;
use crate::graph::{Attributes, Graph};
use crate::limits::MAX_INCHES;
use crate::notes::{Notes, class};
use crate::value::{boolean, bounds, leading_number};

/// Points in an inch.
const PER_INCH: f64 = 72.0;

/// The space round a graph whose file gives none, in points.
const USUAL_PAD: f64 = 4.0;

/// Least space between nodes or ranks, in inches.
const LEAST_GAP: f64 = 0.02;

/// Which way the ranks of a graph follow each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    TopToBottom,
    LeftToRight,
    BottomToTop,
    RightToLeft,
}

/// How an edge the file gives no path is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Routes {
    /// Along right angles, drawn as curves: what a graph that says nothing gets.
    Curved,
    /// From end to end, in one straight piece (`line`, `false`).
    Straight,
    /// From end to end in straight pieces, which bend past the nodes in the way (`polyline`).
    Polyline,
    /// Along right angles.
    RightAngle,
    /// Not at all: the edges are there and do not show.
    Hidden,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphLook {
    /// `None` when the file carries no layout, or not a whole one: the drawing is then laid out anew.
    pub layout: Option<FileLayout>,
    pub direction: Direction,
    /// Least space between the nodes of a rank, and between ranks, in inches.
    pub gaps: (f64, f64),
    pub routes: Routes,
}

impl GraphLook {
    pub fn read(graph: &Graph, notes: &mut Notes) -> GraphLook {
        let attributes = &graph.attributes;
        note_unread(attributes, Object::Graph, notes);
        note_subgraphs(graph, notes);
        for cluster in &graph.clusters {
            notes.add(class::CLUSTERS_UNFRAMED, &cluster.name);
        }
        if attributes.text("label").is_some() {
            notes.add(class::LABEL_DROPPED, "graph label");
        }
        let direction = match attributes.text("rankdir") {
            None | Some("TB") => Direction::TopToBottom,
            Some("LR") => Direction::LeftToRight,
            Some("BT") => Direction::BottomToTop,
            Some("RL") => Direction::RightToLeft,
            Some(text) => {
                notes.invalid("rankdir", text);
                Direction::TopToBottom
            }
        };
        let gap = |name: &str, usual: f64, notes: &mut Notes| measure(attributes, name, (LEAST_GAP, MAX_INCHES), notes).unwrap_or(usual);
        GraphLook {
            layout: layout(graph, notes),
            direction,
            gaps: (gap("nodesep", 0.25, notes), gap("ranksep", 0.5, notes)),
            routes: routes(attributes, notes),
        }
    }
}

/// The layout of a file whose graph has a box and whose every node has a place.
fn layout(graph: &Graph, notes: &mut Notes) -> Option<FileLayout> {
    let text = graph.attributes.text("bb").filter(|_| !graph.nodes.is_empty())?;
    let Some(bounds) = bounds(text) else {
        notes.invalid("bb", text);
        return None;
    };
    let mut places = Vec::with_capacity(graph.nodes.len());
    for node in &graph.nodes {
        let Some(at) = place(node) else {
            notes.add(class::LAYOUT_PARTIAL, &node.name);
            return None;
        };
        places.push(at);
    }
    Some(FileLayout { bounds, pad: pad(&graph.attributes, notes), places })
}

/// The space round a graph: one number of inches, or two.
fn pad(attributes: &Attributes, notes: &mut Notes) -> (f64, f64) {
    let usual = (USUAL_PAD, USUAL_PAD);
    let Some(text) = attributes.text("pad") else { return usual };
    let fits = |inches: f64| (0.0..=MAX_INCHES).contains(&inches);
    let across = leading_number(text).filter(|(across, _)| fits(*across));
    let both = across.and_then(|(across, rest)| match rest.trim_start().strip_prefix(',') {
        Some(rest) => leading_number(rest).filter(|(up, _)| fits(*up)).map(|(up, _)| (across, up)),
        None => Some((across, across)),
    });
    if both.is_none() {
        notes.invalid("pad", text);
    }
    both.map_or(usual, |(across, up)| (across * PER_INCH, up * PER_INCH))
}

fn routes(attributes: &Attributes, notes: &mut Notes) -> Routes {
    // Set to nothing, the attribute says that no edge is drawn, which is not its default.
    let Some(value) = attributes.written("splines") else { return Routes::Curved };
    match value.text.as_ref() {
        "" | "none" => Routes::Hidden,
        "spline" | "curved" | "compound" => Routes::Curved,
        "line" => Routes::Straight,
        "polyline" => Routes::Polyline,
        "ortho" => Routes::RightAngle,
        text => match boolean(text) {
            Some(true) => Routes::Curved,
            Some(false) => Routes::Straight,
            None => {
                notes.invalid("splines", text);
                Routes::Curved
            }
        },
    }
}
