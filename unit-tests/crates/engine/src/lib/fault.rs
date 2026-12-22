//! Faults a test asks for: a failure put into the next refit of a group, to show that a failure of a group's own refit is said and not swallowed.

use std::cell::Cell;

thread_local! {
    /// Makes the next group's refit fail, for the test of what a failure comes to.
    static FAIL_NEXT: Cell<bool> = const { Cell::new(false) };
}

/// Makes the next group's refit fail, for the test of what a failure comes to.
pub(crate) fn arm_refit_fail() {
    FAIL_NEXT.with(|c| c.set(true));
}

/// Whether the next group's refit fails: the armed failure is taken away.
pub(crate) fn refit_fails() -> bool {
    FAIL_NEXT.with(|c| c.replace(false))
}
