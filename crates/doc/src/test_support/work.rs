//! Counts of the work the document model does, for the tests that hold a cost to a count: a count does not move with the load on the machine,
//! as a time does, and it tells a lookup built once from one built for each read where a time cannot.
//!
//! A [`Resolver`](crate::Resolver) keeps its own counts of what it built ([`ResolverStats`](crate::ResolverStats)); these are the totals over
//! every resolver of the thread, so that a test can count what a write built (a write makes its resolver inside), and the two scans a test
//! holds to "none": a section looked for among many, and a table of the rows of a large section built.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that
//! bump one compile to nothing. The counts are of the calling thread.

pub(crate) fn find_visit() {}

pub(crate) fn order_cells(_cells: usize) {}

pub(crate) fn resolver_built() {}

pub(crate) fn row_table_built() {}

pub(crate) fn section_examined() {}

pub(crate) fn rows_merge(_rows: usize) {}

pub(crate) fn sections_merge(_sections: usize) {}

pub(crate) fn limit_item() {}

pub(crate) fn stamp_item() {}

pub(crate) fn place_reads(_nodes: usize) {}

pub(crate) fn follow_key_reads(_keys: usize) {}

#[inline]
pub(crate) fn list_read() {}

pub(crate) fn list_copied(_elements: usize) {}
