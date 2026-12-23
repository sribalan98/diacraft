//! A request sent and not yet answered.

use super::{Coverage, serves};

/// A request sent and not yet answered.
pub(super) struct Pending {
    pub(super) serial: u64,
    pub(super) page: u32,
    pub(super) revision: u64,
    pub(super) generation: u64,
    pub(super) px_per_inch: f64,
    pub(super) covers: Coverage,
    pub(super) rough: bool,
    pub(super) attempt: u8,
}

impl Pending {
    pub(super) fn serves(&self, page: u32, generation: u64, revision: u64, px_per_inch: f64, needed: &Coverage) -> bool {
        serves(self.page, self.generation, self.revision, self.px_per_inch, &self.covers, (page, generation, revision, px_per_inch), needed)
    }
}
