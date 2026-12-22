//! Counts of the work the reader does on hostile input, for the tests that hold a cost to a count: a count does not move with the load on the
//! machine, as a time does, and a ratio of two counts is exact where a ratio of two times is not.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that
//! bump one compile to nothing. The counts are of the calling thread, and the reader works on the thread that calls it.

pub(crate) fn name_comparison(_: usize) {}

pub(crate) fn name_bytes_looked_at(_: usize) {}
