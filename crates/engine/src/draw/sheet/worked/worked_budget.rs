//! A number of steps that readers share: the steps for the cells that hold a formula and no saved value that one operation may spend in all.

use std::cell::Cell;
use std::rc::Rc;

use super::{CURRENT, WorkedScope};
use crate::threads::Replaced;

/// A number of steps that readers share: the steps for the cells that hold a formula and no saved value that one operation may spend in all. Cloning it shares it.
#[derive(Clone, Debug)]
pub struct WorkedBudget(Rc<Cell<u64>>);

impl WorkedBudget {
    /// A budget of `steps`.
    pub fn new(steps: u64) -> WorkedBudget {
        WorkedBudget(Rc::new(Cell::new(steps)))
    }

    /// The steps left.
    pub fn left(&self) -> u64 {
        self.0.get()
    }

    /// Makes the readers made on this thread, until the guard is dropped, take their steps from this budget. A scope inside another puts the outer one back when it ends.
    pub fn enter(&self) -> WorkedScope {
        WorkedScope { _replaced: Replaced::enter(&CURRENT, Some(self.clone())) }
    }

    /// Takes up to `most` steps out of what is left, and says how many.
    pub(super) fn take(&self, most: u64) -> u64 {
        let taken = self.0.get().min(most);
        self.0.set(self.0.get().saturating_sub(taken));
        taken
    }

    /// Puts steps back that a reader took and did not spend.
    pub(super) fn give_back(&self, steps: u64) {
        self.0.set(self.0.get().saturating_add(steps));
    }
}
