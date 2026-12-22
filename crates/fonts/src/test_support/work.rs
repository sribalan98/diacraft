//! Counts of the work the font code does on hostile input, for the tests that hold a cost to a count: a count does not move with the load
//! on the machine, as a time does, and it tells a record read in full from one read to its sixth character where a time cannot.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that
//! bump one compile to nothing. The counts are of the calling thread, and the font code works on the thread that calls it.

pub(crate) fn language_tag() {}

pub(crate) fn language_tag_char() {}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn file_bytes(_: u64) {}

pub(crate) fn path_elements_held(_: usize) {}
