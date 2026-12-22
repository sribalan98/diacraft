//! Work tallies for tests: what a graph kept between edits did, so that a property test can say it went down every path.

use std::cell::Cell;
use std::thread::LocalKey;

thread_local! {
    /// Graphs made by a walk of the whole page.
    pub static MADE: Cell<u64> = const { Cell::new(0) };
    /// Graphs kept as they were: the page is the very allocation the graph was made for.
    pub static SAME_PAGE: Cell<u64> = const { Cell::new(0) };
    /// Graphs brought up to date by what the edits since replaced.
    pub static PUT_RIGHT: Cell<u64> = const { Cell::new(0) };
    /// Graphs given up for a change they do not follow, and made again.
    pub static GIVEN_UP: Cell<u64> = const { Cell::new(0) };
    /// Graphs brought up to date with shapes added at the end of the page.
    pub static APPENDED: Cell<u64> = const { Cell::new(0) };
    /// Sheets whose formulas changed, classified again.
    pub static RECLASSIFIED: Cell<u64> = const { Cell::new(0) };
    /// Sheets replaced whose formulas were the same.
    pub static VALUES_ONLY: Cell<u64> = const { Cell::new(0) };
    /// Sheets that gained, lost or retyped a row, which put right the sheets that read them.
    pub static ROWS_CHANGED: Cell<u64> = const { Cell::new(0) };
    /// Comparisons of a page's shapes made in step with the copy before.
    pub static IN_STEP: Cell<u64> = const { Cell::new(0) };
    /// Comparisons of a page's shapes made by `ID` (the pass over both copies), by `changes_between_with`.
    pub static BY_ID: Cell<u64> = const { Cell::new(0) };
    /// Comparisons in step in which a comparison of two sheets gave up.
    pub static GAVE_UP_IN_STEP: Cell<u64> = const { Cell::new(0) };
}

pub fn get(counter: &'static LocalKey<Cell<u64>>) -> u64 {
    counter.with(Cell::get)
}

pub(crate) fn graph_made() {
    MADE.with(|c| c.set(c.get() + 1));
}

pub(crate) fn same_page() {
    SAME_PAGE.with(|c| c.set(c.get() + 1));
}

pub(crate) fn put_right() {
    PUT_RIGHT.with(|c| c.set(c.get() + 1));
}

pub(crate) fn given_up() {
    GIVEN_UP.with(|c| c.set(c.get() + 1));
}

pub(crate) fn appended() {
    APPENDED.with(|c| c.set(c.get() + 1));
}

pub(crate) fn reclassified() {
    RECLASSIFIED.with(|c| c.set(c.get() + 1));
}

pub(crate) fn values_only() {
    VALUES_ONLY.with(|c| c.set(c.get() + 1));
}

pub(crate) fn rows_changed() {
    ROWS_CHANGED.with(|c| c.set(c.get() + 1));
}

pub(crate) fn compared_in_step(calm: bool) {
    IN_STEP.with(|c| c.set(c.get() + 1));
    if !calm {
        GAVE_UP_IN_STEP.with(|c| c.set(c.get() + 1));
    }
}

pub(crate) fn by_id(known_was_asked: bool) {
    if known_was_asked {
        BY_ID.with(|c| c.set(c.get() + 1));
    }
}
