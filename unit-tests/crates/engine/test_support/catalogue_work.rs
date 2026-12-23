//! Counts of the work the built-in catalogue does, for the tests that hold a cost to a count: a count does not move with the load on the machine, as a time does.
//!
//! A **descriptor** is a master as the catalogue holds it: static data that no program has to build. A listing, a search and a lookup by key read descriptors. What is heavy is **making**
//! a master: its `Geometry` sections, its cells and its text, for a drawing or a scratch drawing. So the counts keep the two apart, and a test holds a listing and a search to no geometry
//! at all, and a lookup to a bounded number of descriptors.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that bump one compile to nothing. The counts
//! are of the calling thread.

use std::cell::Cell;

thread_local! {
    static COUNTS: Cell<Counts> =
        const { Cell::new(Counts { examined: 0, lookups: 0, indexed: 0, resolved: 0, entries: 0, geometry: 0, masters: 0 }) };
}

/// What the calling thread's catalogue did since [`reset`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Master descriptors a walk read: of a listing, of a search, and of a lookup by key that compared them.
    pub examined: u64,
    /// Lookups of one master by its id or its name.
    pub lookups: u64,
    /// Descriptors read to make the index that lookups use, which is made once.
    pub indexed: u64,
    /// Descriptors read to resolve the listings of the stencils that name their members, which are resolved once: no lookup and no index.
    pub resolved: u64,
    /// Entries a listing or a search answer made of a built-in master.
    pub entries: u64,
    /// Outlines made into `Geometry` sections: the heavy part of a master.
    pub geometry: u64,
    /// Masters made whole, for a drawing or a scratch drawing.
    pub masters: u64,
}

/// What the calling thread's catalogue did since [`reset`].
#[must_use]
pub fn counts() -> Counts {
    COUNTS.with(Cell::get)
}

/// Starts every count over.
pub fn reset() {
    COUNTS.with(|c| c.set(Counts::default()));
}

pub(crate) fn count(change: impl FnOnce(&mut Counts)) {
    COUNTS.with(|c| {
        let mut now = c.get();
        change(&mut now);
        c.set(now);
    });
}

/// About how many bytes the index of the catalogue the calling thread reads takes (making it if no lookup has yet); `None` where the catalogue is too large to index.
#[must_use]
pub fn index_bytes() -> Option<usize> {
    crate::stencil::catalogue::seams::index_bytes()
}

/// One descriptor was read by a walk.
#[inline]
pub(crate) fn examined() {
    count(|c| c.examined = c.examined.saturating_add(1));
}

/// One lookup of a master by id or name began.
#[inline]
pub(crate) fn lookup() {
    count(|c| c.lookups = c.lookups.saturating_add(1));
}

/// One descriptor was read to make the index.
#[inline]
pub(crate) fn indexed() {
    count(|c| c.indexed = c.indexed.saturating_add(1));
}

/// One descriptor was read to resolve the listings of the stencils that name their members.
#[inline]
pub(crate) fn resolved() {
    count(|c| c.resolved = c.resolved.saturating_add(1));
}

/// One listing entry of a built-in master was made.
#[inline]
pub(crate) fn entry() {
    count(|c| c.entries = c.entries.saturating_add(1));
}

/// One outline was made into `Geometry` sections.
#[inline]
pub(crate) fn geometry() {
    count(|c| c.geometry = c.geometry.saturating_add(1));
}

/// One master was made whole.
#[inline]
pub(crate) fn master() {
    count(|c| c.masters = c.masters.saturating_add(1));
}
