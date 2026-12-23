//! Visits that the unit tests and the Kani harnesses count: the nodes of kept markup that the charge of a replacement's copy visits, a bound that does not depend on the speed
//! of the machine.

use std::cell::Cell;

thread_local! {
    /// The nodes of kept markup that the charge of a replacement's copy has visited in this thread.
    pub(crate) static MARKUP_VISITS: Cell<usize> = const { Cell::new(0) };
}

/// Counts a node of kept markup that the charge of a replacement's copy visits.
pub(crate) fn markup_visited() {
    MARKUP_VISITS.set(MARKUP_VISITS.get() + 1);
}
