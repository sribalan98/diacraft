//! Seams of the catalogue for the tests: the bytes its index holds and the shipped catalogue of the tables.

use super::Catalogue;
use super::index_part::Index;

impl Catalogue {
    /// About how many bytes the index takes; `None` where the catalogue is too large for one.
    pub(in crate::stencil) fn index_bytes(&self) -> Option<usize> {
        self.index().map(Index::held_bytes)
    }
}

/// About how many bytes the calling thread's catalogue's index takes; `None` where the catalogue is too large for one.
pub(crate) fn index_bytes() -> Option<usize> {
    super::current().index_bytes()
}

/// The catalogue of the shipped stencils' tables, with the records of the index: what a test's shipped catalogue reads.
#[cfg(test)]
pub(crate) fn shipped_tables() -> &'static Catalogue {
    use std::sync::LazyLock;

    static SHIPPED: LazyLock<Catalogue> = LazyLock::new(|| {
        let mut catalogue = Catalogue::with_families(super::super::shipped_stencils(), super::FAMILIES);
        catalogue.records = super::index::records();
        catalogue
    });
    &SHIPPED
}
