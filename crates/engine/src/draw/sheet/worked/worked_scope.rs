//! For as long as it lives, the readers made on this thread take their steps from the budget that was entered.

use super::{CURRENT, WorkedBudget};

/// For as long as it lives, the readers made on this thread take their steps from the budget that was entered.
#[derive(Debug)]
pub struct WorkedScope {
    pub(super) previous: Option<WorkedBudget>,
}

impl Drop for WorkedScope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        CURRENT.with(|current| *current.borrow_mut() = previous);
    }
}
