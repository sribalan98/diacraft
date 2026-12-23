//! The counts of what a rename reads, for the test that holds a Replace All of many shape names to one look at the drawing.

use std::cell::Cell;

thread_local! {
    /// The sheets and shapes read to find the links and what they reach.
    pub(super) static LINK_READS: Cell<usize> = const { Cell::new(0) };
    /// The sheets read to find the cells whose formulas read a name.
    pub(super) static NAME_READS: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn link_read() {
    LINK_READS.set(LINK_READS.get().saturating_add(1));
}

pub(super) fn name_read() {
    NAME_READS.set(NAME_READS.get().saturating_add(1));
}
