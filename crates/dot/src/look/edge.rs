//! The look of an edge and what its ends are glued to.

use super::known::{Object, note_unread};
use super::node::note_label;
use super::{Letters, Line, letters, line, measure, paint};
use crate::arrow::{self, Mark};
use crate::graph::{Attributes, Edge, Graph, Port};
use crate::label::{self, Label, Names};
use crate::notes::{Notes, class};
use crate::port::{Compass, Spot, spot};
use crate::spline::{self, Path};
use crate::style;
use crate::value::{Point, point};

/// Most characters of an edge's name in a note.
const NAME_CHARS: usize = 64;

/// What an end of an edge is glued to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glue {
    /// The whole node: the drawing finds the place.
    Whole,
    /// A compass point of the node's box, never [`Compass::Any`].
    Point(Compass),
}

/// One end of an edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndLook {
    /// The number of the mark drawn there, 0 for none.
    pub mark: u8,
    pub glue: Glue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EdgeLook {
    pub tail: EndLook,
    pub head: EndLook,
    /// How long the marks are: 1 is the usual length.
    pub arrow_size: f64,
    pub line: Line,
    /// Whether the edge is there and nothing of it shows.
    pub hidden: bool,
    pub label: Label,
    pub letters: Letters,
    /// The path the file gives the edge, when the file carries a layout.
    pub path: Option<Path>,
    /// Where the file puts the middle of the label, when it carries a layout and gives the edge a path.
    pub label_at: Option<Point>,
}

impl EdgeLook {
    /// The look of `edge`. `ports` holds, for each node of the graph, the ports whose names are compass points ([`super::NodeLook::ports`]); `placed` says whether the file carries a
    /// layout, without which a path says nothing.
    pub fn read(graph: &Graph, edge: &Edge, ports: &[Vec<&'static str>], placed: bool, notes: &mut Notes) -> EdgeLook {
        let attributes = &edge.attributes;
        note_unread(attributes, Object::Edge, notes);
        let style = style::read(attributes.text("style").unwrap_or_default(), notes);
        let colour = paint(attributes, "color", notes);
        let line = line(attributes, colour, &style, notes);
        let (tail_marked, head_marked) = marked(attributes, graph.directed, notes);
        let mut mark = |marked: bool, name: &str| if marked && !style.hidden { mark(attributes, name, notes) } else { 0 };
        let (tail_mark, head_mark) = (mark(tail_marked, "arrowtail"), mark(head_marked, "arrowhead"));
        let mut glue = |node: usize, port: Option<&Port>, name: &str| {
            let own = ports.get(node).map(Vec::as_slice).unwrap_or_default();
            let called = graph.nodes.get(node).map_or("", |node| node.name.as_ref());
            glue(attributes, (called, own), port, name, notes)
        };
        let tail = EndLook { mark: tail_mark, glue: glue(edge.tail, edge.tail_port.as_ref(), "tailport") };
        let head = EndLook { mark: head_mark, glue: glue(edge.head, edge.head_port.as_ref(), "headport") };
        let path = if placed { path(graph, edge, notes) } else { None };
        let label = edge_label(graph, edge, notes);
        let look = EdgeLook {
            label_at: if path.is_some() && !label.paragraphs.is_empty() { label_at(attributes, notes) } else { None },
            tail,
            head,
            arrow_size: measure(attributes, "arrowsize", (0.0, f64::MAX), notes).unwrap_or(1.0),
            line,
            hidden: style.hidden,
            label,
            letters: letters(attributes, notes),
            path,
        };
        // With no path of the file the drawing gives the loop's end a side of its own: the file's port is not kept.
        if edge.tail == edge.head && look.path.is_none() && look.ends_at_one_port() {
            notes.add(class::LOOP_PORT_MOVED, &graph.edge_name(edge, NAME_CHARS));
        }
        look
    }

    /// Whether both ends are glued to the same compass point: of a loop, that it leaves and returns at one place.
    pub fn ends_at_one_port(&self) -> bool {
        self.tail.glue == self.head.glue && matches!(self.tail.glue, Glue::Point(_))
    }
}

/// Which ends have a mark: the tail's and the head's.
fn marked(attributes: &Attributes, directed: bool, notes: &mut Notes) -> (bool, bool) {
    match attributes.text("dir") {
        Some("forward") => (false, true),
        Some("back") => (true, false),
        Some("both") => (true, true),
        Some("none") => (false, false),
        other => {
            if let Some(text) = other {
                notes.invalid("dir", text);
            }
            (false, directed)
        }
    }
}

/// The mark attribute `name` says, the usual one when it says none.
fn mark(attributes: &Attributes, name: &str, notes: &mut Notes) -> u8 {
    let text = attributes.text(name).unwrap_or("normal");
    match arrow::mark(text) {
        Some(Mark { code, approximate }) => {
            if approximate {
                notes.add(class::ARROW_APPROXIMATED, text);
            }
            code
        }
        None => {
            notes.invalid(name, text);
            4
        }
    }
}

/// What an end at the node called `called`, with the ports `own`, is glued to. The edge's own attribute `name` wins over the port its statement wrote after the node, and that over a
/// default.
fn glue(attributes: &Attributes, (called, own): (&str, &[&str]), port: Option<&Port>, name: &str, notes: &mut Notes) -> Glue {
    let set = attributes.own.get(name).map(|value| value.text.as_ref()).filter(|text| !text.is_empty());
    let (first, second) = match (set, port) {
        (Some(text), _) => Port::words(text),
        (None, Some(port)) => (port.first.as_ref(), port.second.as_deref()),
        (None, None) => match attributes.text(name) {
            Some(text) => Port::words(text),
            None => return Glue::Whole,
        },
    };
    match spot(first, second, own) {
        Spot::At(Compass::Any) => Glue::Whole,
        Spot::At(point) => Glue::Point(point),
        Spot::Named(port) => {
            // Each is cut before the two are joined: a name may be a megabyte.
            let cut = |text: &str| text.chars().take(NAME_CHARS).collect::<String>();
            notes.add(class::PORT_UNSUPPORTED, &format!("{}:{}", cut(called), cut(port)));
            Glue::Whole
        }
    }
}

fn edge_label(graph: &Graph, edge: &Edge, notes: &mut Notes) -> Label {
    let Some(value) = edge.attributes.written("label") else { return Label::default() };
    let name = |at: usize| graph.nodes.get(at).map_or("", |node| node.name.as_ref());
    let operator = if graph.directed { "->" } else { "--" };
    let names = Names { graph: &graph.name, tail: name(edge.tail), head: name(edge.head), operator, ..Names::default() };
    let label = label::read(value, &names);
    note_label(&label, &graph.edge_name(edge, NAME_CHARS), notes);
    label
}

fn label_at(attributes: &Attributes, notes: &mut Notes) -> Option<Point> {
    let text = attributes.text("lp")?;
    let at = point(text);
    if at.is_none() {
        notes.invalid("lp", text);
    }
    at
}

fn path(graph: &Graph, edge: &Edge, notes: &mut Notes) -> Option<Path> {
    let text = edge.attributes.text("pos")?;
    let found = spline::read(text);
    match &found {
        Some((_, true)) => notes.add(class::EDGE_PATH_EXTRA, &graph.edge_name(edge, NAME_CHARS)),
        Some((_, false)) => {}
        None => notes.add(class::EDGE_PATH_INVALID, &graph.edge_name(edge, NAME_CHARS)),
    }
    found.map(|(path, _)| path)
}
