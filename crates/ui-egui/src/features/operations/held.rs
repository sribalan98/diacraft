//! The answers the engine gave for one drawing, revision, page and selection.

use super::Verdict;

/// The answers the engine gave for one drawing, revision, page and selection.
pub(super) struct Held {
    pub(super) generation: u64,
    pub(super) revision: u64,
    pub(super) page: u32,
    pub(super) ids: Vec<u32>,
    /// One for each operation, asked for only when something wants it.
    pub(super) answers: [Option<Verdict>; 9],
}

impl Held {
    pub(super) fn is_for(&self, generation: u64, revision: u64, page: u32, ids: &[u32]) -> bool {
        (self.generation, self.revision, self.page) == (generation, revision, page) && self.ids == ids
    }
}
