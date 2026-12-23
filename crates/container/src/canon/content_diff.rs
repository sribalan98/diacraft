//! What the comparison found.

use super::Difference;

/// What the comparison found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContentDiff {
    /// The first [`MAX_SHOWN`](crate::canon::MAX_SHOWN) differences, in the order the parts (by name) and the documents give them.
    pub shown: Vec<Difference>,
    /// How many differences there are, exactly.
    pub count: u64,
}

impl ContentDiff {
    /// Whether the two have the same content.
    pub fn same(&self) -> bool {
        self.count == 0
    }
}
