//! A graph as the file says it: its nodes and edges in the order they are first mentioned, each with its attributes.

mod attributes;

pub use attributes::{Attributes, Map, Value};

use std::sync::Arc;

use crate::notes::Notes;

/// The port of a node an edge names after a colon: `node:first` or `node:first:second`. What `first` is, a port's name or a compass point, depends on the node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub first: Arc<str>,
    pub second: Option<Arc<str>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub name: Arc<str>,
    pub attributes: Attributes,
}

/// An edge from its tail to its head, both places in [`Graph::nodes`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub tail: usize,
    pub head: usize,
    pub tail_port: Option<Port>,
    pub head_port: Option<Port>,
    pub attributes: Attributes,
}

/// A subgraph that is drawn with a frame in the graph language: its name says so, or its attribute `cluster`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cluster {
    /// Empty for a subgraph with no name.
    pub name: Arc<str>,
}

/// The first graph of a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub directed: bool,
    /// Empty for a graph with no name.
    pub name: Arc<str>,
    pub attributes: Attributes,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub clusters: Vec<Cluster>,
    /// The attributes subgraphs set, each name once for each subgraph, in the order they were set.
    pub(crate) subgraph_attributes: Vec<Arc<str>>,
    /// What the language itself could not keep: further graphs, text that is not UTF-8, numerals followed by letters.
    pub notes: Notes,
}

impl Graph {
    /// The name of `edge`: its tail, the graph's edge operator and its head, no longer than `most` characters.
    pub fn edge_name(&self, edge: &Edge, most: usize) -> String {
        let name = |at: usize| self.nodes.get(at).map_or("", |node| node.name.as_ref());
        let operator = if self.directed { "->" } else { "--" };
        name(edge.tail).chars().chain(operator.chars()).chain(name(edge.head).chars()).take(most).collect()
    }
}
