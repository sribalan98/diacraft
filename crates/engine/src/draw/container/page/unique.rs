//! A list of shapes that holds each once and keeps the order they came in: a set beside a vector, so that a shape is asked about in one step and never by a search of the list (the security scan's second finding: `out.contains` in a loop is the square of the length).

use std::collections::HashSet;

/// A list of shapes that holds each once and keeps the order they came in: a set beside a vector, so that a shape is asked about in one step and never by a search of the list
/// (the security scan's second finding: `out.contains` in a loop is the square of the length).
#[derive(Debug, Default)]
pub(in crate::draw::container) struct Unique {
    seen: HashSet<u32>,
    order: Vec<u32>,
}

impl Unique {
    pub(in crate::draw::container) fn new() -> Unique {
        Unique::default()
    }

    /// Adds the shape unless it is there. → whether it was added.
    pub(in crate::draw::container) fn push(&mut self, id: u32) -> bool {
        crate::tally::draw::unique_probe();
        let added = self.seen.insert(id);
        if added {
            self.order.push(id);
        }
        added
    }

    pub(in crate::draw::container) fn len(&self) -> usize {
        self.order.len()
    }

    pub(in crate::draw::container) fn into_vec(self) -> Vec<u32> {
        self.order
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/container/page/unique/probes.rs"]
mod probes;
