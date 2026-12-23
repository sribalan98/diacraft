//! Readers for the flattened shapes' tests.

use super::Flattened;

impl Flattened {
    /// How many shapes.
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether an earlier save flattened the shape.
    pub(crate) fn contains(&self, page: u32, shape: u32) -> bool {
        self.entries.contains_key(&(page, shape))
    }
}
