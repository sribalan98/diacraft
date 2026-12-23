//! An entry of the heap: the smallest cost first, of equal ones the greatest cost so far (the deepest, nearest the goal), of those the first reached.

use std::cmp::Ordering;

/// An entry of the heap: the smallest cost first, of equal ones the greatest cost so far (the deepest, nearest the goal), of those the first reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Item {
    pub(super) f: i64,
    pub(super) g: i64,
    /// A key that turning and mirroring the scene leave as it is (how far the state is from the line between the ends, and from the begin), so that of equal states the
    /// order does not favour a side.
    pub(super) tie: (i64, i64, i64),
    pub(super) seq: u64,
    pub(super) id: u32,
}

impl Ord for Item {
    fn cmp(&self, other: &Item) -> Ordering {
        other.f.cmp(&self.f).then(self.g.cmp(&other.g)).then(other.tie.cmp(&self.tie)).then(other.seq.cmp(&self.seq))
    }
}

impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Item) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
