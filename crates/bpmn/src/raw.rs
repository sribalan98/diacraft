//! What a file holds before its references are followed: every element with the ids it names, borrowed from the XML tree.

use std::collections::HashMap;
use std::sync::Arc;

use crate::model::{Direction, Kind, Point, Task, Trigger};
use crate::notes::Notes;

/// A reference as the file writes it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ref<'a> {
    /// The id it names in this file. `None` for one that names another file's element, and for a missing one.
    pub(crate) id: Option<&'a str>,
    /// The attribute or the element that holds it.
    pub(crate) attribute: &'static str,
}

/// What the first element with an id is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    Node(usize),
    Flow(usize),
    Participant(usize),
    Lane(usize),
    Process(usize),
    CategoryValue(usize),
    GlobalTask(Task),
    /// An event definition at the root of the file.
    Definition(Trigger),
    Choreography,
    /// An element left out and counted already: a shape that names it is not told again.
    Dropped,
    /// An element nothing is drawn for.
    Other,
}

/// Where in the model a node comes from, which says who may name it and when it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    /// An activity, an event or a gateway.
    Step,
    Boundary,
    DataObject,
    DataObjectReference,
    /// An input or an output of a process.
    ProcessData,
    DataStore,
    DataStoreReference,
    Message,
    Annotation,
    Group,
}

/// The sub-process and the process an element is in.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Inside {
    pub(crate) process: Option<usize>,
    /// The sub-process, as a place in the list of nodes.
    pub(crate) parent: Option<usize>,
    /// How many sub-processes are round it.
    pub(crate) depth: usize,
}

#[derive(Debug)]
pub(crate) struct RawNode<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    pub(crate) text: Arc<str>,
    pub(crate) kind: Kind,
    pub(crate) origin: Origin,
    pub(crate) inside: Inside,
    /// The element it stands for, is attached to or calls.
    pub(crate) refers: Option<Ref<'a>>,
    /// The flow it takes when no other applies.
    pub(crate) default: Option<Ref<'a>>,
    pub(crate) event: Definitions<'a>,
}

/// The definitions of an event: the kinds of those it holds, the ones it names, and whether all of them have to happen.
#[derive(Debug, Default)]
pub(crate) struct Definitions<'a> {
    pub(crate) own: Vec<Trigger>,
    pub(crate) named: Vec<Ref<'a>>,
    pub(crate) is_parallel: bool,
}

#[derive(Debug)]
pub(crate) struct RawFlow<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    pub(crate) sort: Sort,
    pub(crate) sources: Vec<Ref<'a>>,
    pub(crate) target: Option<Ref<'a>>,
    pub(crate) inside: Inside,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sort {
    Sequence {
        has_condition: bool,
    },
    Message,
    Association(Direction),
    /// Data that goes into the activity or the event at this place in the list of nodes, and data that comes out of it.
    Input {
        owner: usize,
    },
    Output {
        owner: usize,
    },
}

#[derive(Debug)]
pub(crate) struct RawProcess<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    /// The lanes of its first lane set that hold no others, in the order of the file.
    pub(crate) lanes: Vec<usize>,
}

#[derive(Debug)]
pub(crate) struct RawLane<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    pub(crate) process: usize,
    pub(crate) members: Vec<Ref<'a>>,
}

#[derive(Debug)]
pub(crate) struct Participant<'a> {
    pub(crate) id: &'a str,
    pub(crate) name: Arc<str>,
    pub(crate) documentation: Arc<str>,
    pub(crate) process: Option<Ref<'a>>,
    pub(crate) many: bool,
}

/// A box as the file writes it. A number that is none, or past the furthest coordinate, is `None`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct RawBounds {
    pub(crate) x: Option<f64>,
    pub(crate) y: Option<f64>,
    pub(crate) width: Option<f64>,
    pub(crate) height: Option<f64>,
}

/// A valid box in units of the diagram, y down: its upper left corner, its width and its height, both above 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bounds {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

#[derive(Debug)]
pub(crate) struct RawShape<'a> {
    pub(crate) id: &'a str,
    pub(crate) of: Option<Ref<'a>>,
    pub(crate) bounds: RawBounds,
    pub(crate) label: Option<Bounds>,
    pub(crate) is_expanded: bool,
    pub(crate) has_marker: bool,
    pub(crate) is_vertical: bool,
}

#[derive(Debug)]
pub(crate) struct RawEdge<'a> {
    pub(crate) id: &'a str,
    pub(crate) of: Option<Ref<'a>>,
    /// The shape or the edge it is drawn from and to, when the file says one.
    pub(crate) from: Option<Ref<'a>>,
    pub(crate) to: Option<Ref<'a>>,
    /// The waypoints that are points, in units of the diagram.
    pub(crate) points: Vec<Point>,
    /// Whether every waypoint was one.
    pub(crate) is_whole: bool,
    pub(crate) has_envelope: bool,
    pub(crate) label: Option<Bounds>,
}

#[derive(Debug, Default)]
pub(crate) struct RawDiagram<'a> {
    pub(crate) name: Arc<str>,
    pub(crate) resolution: Option<&'a str>,
    pub(crate) plane: Option<Ref<'a>>,
    pub(crate) shapes: Vec<RawShape<'a>>,
    pub(crate) edges: Vec<RawEdge<'a>>,
}

/// What an element of a diagram with an id is: a shape or an edge of the diagram at the first place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drawn {
    Shape(usize, usize),
    Edge(usize, usize),
}

#[derive(Debug, Default)]
pub(crate) struct Raw<'a> {
    pub(crate) nodes: Vec<RawNode<'a>>,
    pub(crate) flows: Vec<RawFlow<'a>>,
    pub(crate) processes: Vec<RawProcess<'a>>,
    pub(crate) lanes: Vec<RawLane<'a>>,
    pub(crate) participants: Vec<Participant<'a>>,
    /// The labels of the category values.
    pub(crate) categories: Vec<Arc<str>>,
    pub(crate) owners: HashMap<&'a str, Owner>,
    pub(crate) diagrams: Vec<RawDiagram<'a>>,
    pub(crate) drawn: HashMap<&'a str, Drawn>,
    pub(crate) notes: Notes,
}

impl RawBounds {
    pub(crate) fn valid(&self) -> Option<Bounds> {
        let (x, y, width, height) = (self.x?, self.y?, self.width?, self.height?);
        (width > 0.0 && height > 0.0).then_some(Bounds { x, y, width, height })
    }

    pub(crate) fn corner(&self) -> Option<Point> {
        self.x.zip(self.y)
    }
}
