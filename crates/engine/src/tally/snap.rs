//! Work tallies of snapping as shipped: nothing is counted.

/// Counts the rows of `Connect` a pass read.
pub(crate) fn rows_read(_n: usize) {}

/// Counts the shapes a walk looked at.
pub(crate) fn shapes_read(_n: usize) {}

/// Counts one guide looked at as a follower of another.
pub(crate) fn follower_read() {}

/// Counts the cells written.
pub(crate) fn cells_written(_n: usize) {}

/// Keeps the library's answer to the last query of this thread, for the harness.
pub(crate) fn record_last(_res: &craft_snap::Snapped) {}
