//! Counts of the work the built-in catalogue does, for the tests that hold a cost to a count: a count does not move with the load on the machine, as a time does.
//!
//! A **descriptor** is a master as the catalogue holds it: static data that no program has to build. A listing, a search and a lookup by key read descriptors. What is heavy is **making**
//! a master: its `Geometry` sections, its cells and its text, for a drawing or a scratch drawing. So the counts keep the two apart, and a test holds a listing and a search to no geometry
//! at all, and a lookup to a bounded number of descriptors.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that bump one compile to nothing. The counts
//! are of the calling thread.

/// One descriptor was read by a walk.
#[inline]
pub(crate) fn examined() {}

/// One lookup of a master by id or name began.
#[inline]
pub(crate) fn lookup() {}

/// One descriptor was read to make the index.
#[inline]
pub(crate) fn indexed() {}

/// One descriptor was read to resolve the listings of the stencils that name their members.
#[inline]
pub(crate) fn resolved() {}

/// One listing entry of a built-in master was made.
#[inline]
pub(crate) fn entry() {}

/// One outline was made into `Geometry` sections.
#[inline]
pub(crate) fn geometry() {}

/// One master was made whole.
#[inline]
pub(crate) fn master() {}
