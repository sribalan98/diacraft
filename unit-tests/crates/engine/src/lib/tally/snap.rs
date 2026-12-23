//! Work tallies of snapping for tests: the rows read, the shapes looked at and the cells written of glue to guides, and the library's answer to the last query.

use std::cell::{Cell, RefCell};
use std::thread::LocalKey;

use craft_snap as cs;

thread_local! {
    /// The rows of `Connect` read.
    pub(crate) static ROWS_READ: Cell<usize> = const { Cell::new(0) };
    /// The cells written.
    pub(crate) static CELLS_WRITTEN: Cell<usize> = const { Cell::new(0) };
    /// The shapes looked at.
    pub(crate) static SHAPES_READ: Cell<usize> = const { Cell::new(0) };
    /// The guides looked at as followers.
    pub(crate) static FOLLOWERS_READ: Cell<usize> = const { Cell::new(0) };
    /// What the library gave for the last query of this thread, for the harness to print when the answers differ.
    static LAST: RefCell<Option<cs::Snapped>> = const { RefCell::new(None) };
}

/// The value of a counter.
pub(crate) fn get(counter: &'static LocalKey<Cell<usize>>) -> usize {
    counter.with(Cell::get)
}

/// Sets the counters back to zero.
pub(crate) fn reset() {
    ROWS_READ.with(|c| c.set(0));
    CELLS_WRITTEN.with(|c| c.set(0));
    SHAPES_READ.with(|c| c.set(0));
    FOLLOWERS_READ.with(|c| c.set(0));
}

/// Counts the rows of `Connect` a pass read.
pub(crate) fn rows_read(n: usize) {
    ROWS_READ.with(|c| c.set(c.get().saturating_add(n)));
}

/// Counts the shapes a walk looked at.
pub(crate) fn shapes_read(n: usize) {
    SHAPES_READ.with(|c| c.set(c.get().saturating_add(n)));
}

/// Counts one guide looked at as a follower of another.
pub(crate) fn follower_read() {
    FOLLOWERS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// Counts the cells written.
pub(crate) fn cells_written(n: usize) {
    CELLS_WRITTEN.with(|c| c.set(c.get().saturating_add(n)));
}

/// Keeps the library's answer to the last query of this thread, for the harness to print when the answers differ.
pub(crate) fn record_last(res: &cs::Snapped) {
    LAST.with(|l| *l.borrow_mut() = Some(res.clone()));
}

/// The library's answer to the last query of this thread.
pub(crate) fn last_recorded() -> Option<cs::Snapped> {
    LAST.with(|l| l.borrow().clone())
}
