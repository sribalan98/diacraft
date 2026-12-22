//! What differs in one XML part.

use super::{ElementChange, ElementPath, Moved};

/// What differs in one XML part.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PartDiff {
    /// The part's name.
    pub part: String,
    /// Elements only in the second tree (paths in it), each with all it holds.
    pub added: Vec<ElementPath>,
    /// Elements only in the first tree (paths in it).
    pub removed: Vec<ElementPath>,
    /// Elements in both whose own attributes or content differ (paths in the first).
    pub changed: Vec<ElementChange>,
    /// Elements equal on both sides that are in another order among their siblings.
    pub moved: Vec<Moved>,
    /// Elements in both whose only own difference is white-space-only text (paths in the first).
    pub whitespace: Vec<ElementPath>,
    /// How many of each there were, listed or not.
    pub counts: DiffCounts,
}

/// How many entries of each kind a part's comparison found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DiffCounts {
    pub added: usize,
    pub removed: usize,
    pub changed: usize,
    pub moved: usize,
    pub whitespace: usize,
}

impl PartDiff {
    /// Whether nothing was found to differ.
    pub(super) fn is_empty(&self) -> bool {
        self.counts == DiffCounts::default()
    }
}
