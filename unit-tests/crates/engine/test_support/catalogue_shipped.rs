//! The shipped catalogue's test hook for tests: in the crate's tests the shipped tables with the records of the index; other builds the catalogue made from the records.

use crate::stencil::catalogue::Catalogue;

/// The shipped catalogue of the calling thread's builds.
pub(crate) fn shipped(_from_records: fn() -> &'static Catalogue) -> &'static Catalogue {
    #[cfg(test)]
    {
        crate::stencil::catalogue::seams::shipped_tables()
    }
    #[cfg(not(test))]
    {
        _from_records()
    }
}
