//! The graphs of a file: nodes, edges and the values they hold.

mod data;
mod walk;

use std::sync::Arc;

use crate::label::Label;
use crate::look::{EdgeLook, NodeLook};
use crate::value::Value;

pub(crate) use walk::read;

/// A graph at the top of a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Graph {
    pub id: Option<String>,
    /// The nodes of every level in the order of the file, a node before those inside it.
    pub nodes: Vec<Node>,
    /// The edges in the order of the file.
    pub edges: Vec<Edge>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: String,
    /// The place in [`Graph::nodes`] of the group the node is drawn in: the nearest one it is inside, however deep.
    pub parent: Option<usize>,
    /// Whether it is drawn as a frame round its members.
    pub is_group: bool,
    /// `None` for a node the file gives no look.
    pub look: Option<NodeLook>,
    pub label: Option<Label>,
    pub values: Vec<Named>,
}

/// An end of an edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct End {
    /// The place of its node in [`Graph::nodes`].
    pub node: usize,
    /// Whether the file names a port for it, which the drawing has none of.
    pub names_port: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub source: End,
    pub target: End,
    pub is_directed: bool,
    pub look: Option<EdgeLook>,
    pub label: Option<Label>,
    pub values: Vec<Named>,
}

/// A value and what it is called.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub label: Arc<str>,
    pub value: Value,
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/graphml/src/graph/tests.rs"]
mod tests;
