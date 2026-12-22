//! Readers for the graph's tests.

use std::collections::HashSet;

use super::Graph;

impl Graph {
    /// Whether [`Graph::readers_into`]'s places by sheet are the keys of `cross`, each once: what the tests hold a graph kept through edits to.
    pub(crate) fn targets_agree(&self) -> bool {
        let noted: usize = self.targets.values().map(HashSet::len).sum();
        noted == self.cross.len() && self.cross.keys().all(|(sheet, place)| self.targets.get(sheet).is_some_and(|places| places.contains(place)))
    }
}
