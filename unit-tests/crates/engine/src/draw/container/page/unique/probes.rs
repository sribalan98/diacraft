//! Test-only readers of the unique list.

use super::Unique;

impl Unique {
    /// Whether `id` is in the list.
    pub(in crate::draw::container) fn contains(&self, id: u32) -> bool {
        self.seen.contains(&id)
    }
}
