//! Counts of the recalculation the commits of this thread have made, for the tests of the crates above that hold what an edit costs to a count: a
//! count does not move with the load on the machine, as a time does, and it tells a recalculation of the cells an edit changed from one of the
//! whole page, which a time on a small page cannot.
//!
//! A commit reports its own steps ([`CommitReport`](crate::CommitReport)); these are the totals over every commit the thread made, for the callers
//! that discard the report (the engine's editing commands make theirs inside).
//!
//! Compiled only with the `test-support` feature, which this crate's own tests and the tests of the engine turn on; shipped code carries no counter,
//! and the calls that bump one compile to nothing. The counts are of the calling thread.

pub(crate) fn committed(_: u64) {}

pub(crate) fn stepped(_: u64) {}

pub(crate) fn asked() {}

pub(crate) fn cells_walk(_: usize) {}
