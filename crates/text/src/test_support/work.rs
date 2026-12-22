//! Counts of the work a layout does, for the tests that hold a cost to a count. A count does not move with the load on the machine, as a
//! time does, and it tells a quadratic step from a linear one at a size where a time cannot.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls
//! that bump one compile to nothing. The counts are of the calling thread, which is where a layout runs.

pub(crate) fn cluster_step() {}

pub(crate) fn shaper_call() {}

pub(crate) fn face_search() {}

pub(crate) fn glyph_copy(_n: usize) {}
