//! Test-only readers of the work budget.

use super::Work;

impl Work {
    /// The steps left.
    pub(in crate::draw::container) fn left(&self) -> usize {
        self.left.get()
    }
}
