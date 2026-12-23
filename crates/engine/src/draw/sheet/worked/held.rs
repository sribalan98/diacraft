//! The steps a reader holds out of its budget: what it took and has not spent, given back when the reader ends.

use super::WorkedBudget;

/// The steps a reader holds out of its budget: what it took and has not spent, given back when the reader ends. **This is a type of its own, with no lifetime, so that the
/// reader's end is not a use of the document it reads**: the commands read with a [`Reader`](crate::draw::Reader) and write to the same document when they are done with it, which a
/// `Drop` on a type that borrows the document would not let them do until the end of the scope.
pub(super) struct Held {
    pub(super) budget: WorkedBudget,
    pub(super) steps: u64,
}

impl Drop for Held {
    fn drop(&mut self) {
        self.budget.give_back(self.steps);
    }
}
