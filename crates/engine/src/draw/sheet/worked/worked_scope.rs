//! For as long as it lives, the readers made on this thread take their steps from the budget that was entered.

use super::WorkedBudget;
use crate::threads::Replaced;

/// For as long as it lives, the readers made on this thread take their steps from the budget that was entered.
#[derive(Debug)]
pub struct WorkedScope {
    pub(super) _replaced: Replaced<WorkedBudget>,
}
