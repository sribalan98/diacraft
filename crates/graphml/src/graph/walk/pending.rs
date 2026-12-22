//! An edge whose ends are still the names of its nodes: every node of the graph may come after it.

use crate::graph::{Edge, End};

/// An edge whose ends are still the names of its nodes: every node of the graph may come after it.
pub(super) struct Pending<'a> {
    pub(super) ends: [(&'a str, Option<&'a str>); 2],
    pub(super) id: &'a str,
    pub(super) edge: Edge,
}

impl<'a> Pending<'a> {
    pub(super) fn new(id: Option<&'a str>, ends: [(Option<&'a str>, Option<&'a str>); 2], directed: Option<bool>, usual: bool) -> Pending<'a> {
        let end = End { node: 0, names_port: false };
        let edge = Edge { source: end, target: end, is_directed: directed.unwrap_or(usual), look: None, label: None, values: Vec::new() };
        Pending { ends: ends.map(|(node, port)| (node.unwrap_or_default(), port)), id: id.unwrap_or_default(), edge }
    }

    /// What the edge is called in a note: its id, else its two nodes.
    pub(super) fn name(&self) -> String {
        if self.id.is_empty() { format!("{}->{}", self.ends[0].0, self.ends[1].0) } else { self.id.to_owned() }
    }
}
