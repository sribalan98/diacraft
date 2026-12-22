//! The shipped catalogue's test hook as shipped: the catalogue reads the stencils of the index.

use crate::stencil::catalogue::Catalogue;

/// The shipped catalogue of the calling thread's builds: the one made from the records of the stencil index.
pub(crate) fn shipped(from_records: fn() -> &'static Catalogue) -> &'static Catalogue {
    from_records()
}
