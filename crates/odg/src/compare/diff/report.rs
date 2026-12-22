//! What the walk lists, within the comparison's budget.

use super::PartDiff;

/// What the walk lists, within the comparison's budget.
pub(super) struct Report<'b> {
    pub(super) part: PartDiff,
    pub(super) budget: &'b mut usize,
}

impl Report<'_> {
    /// Whether one more entry may be listed; takes it from the budget when so.
    pub(super) fn take(&mut self) -> bool {
        if *self.budget == 0 {
            return false;
        }
        *self.budget -= 1;
        true
    }
}
