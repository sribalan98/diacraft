//! Counts of the work the reader does on hostile input, for the tests that hold a cost to a count: a count does not move with the load on the
//! machine, as a time does.
//!
//! The reader's own measure of work is its budget (`limits`): every cost that can grow with a record is charged to it before it is paid, and a
//! cap that is reached is reported. These count what the budget does not see: the points of a record gathered into a vector, the slots of an
//! object table passed over, the rectangles of a region gathered, which are the costs a test holds to "not at all" or "once for each".
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that
//! bump one compile to nothing. The counts are of the calling thread, and the reader works on the thread that calls it.

pub(crate) fn points(_: usize) {}

pub(crate) fn slot_passed() {}

pub(crate) fn region_rects(_: usize) {}

pub(crate) fn clip_parts(_: usize) {}

pub(crate) fn clip_points_moved(_: usize) {}

pub(crate) fn bracket_points_held(_: usize) {}

pub(crate) fn object_points(_: u64) {}

pub(crate) fn sweeps_allowed(_: u64) {}
