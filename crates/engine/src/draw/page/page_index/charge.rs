//! The memory a kept page index holds, its entries' allocations and its table, and the hold it is published through.

use diacraft_sheetxml::model::cost::law_bytes;

use crate::memory::Hold;

use super::entry::Entry;

#[derive(Debug)]
pub(super) struct Charge {
    pub(super) hold: Hold,
    /// Allocations behind the entries currently in the table.
    pub(super) entries: u64,
    /// The largest allocation for the table: pruning dead entries does not shrink it.
    pub(super) table: u64,
}

impl Charge {
    /// Update the retained allocation prices after insertion and return the amount to publish.
    pub(super) fn inserted(&mut self, old: u64, new: u64, capacity: usize) -> u64 {
        self.entries = self.entries.saturating_sub(old).saturating_add(new);
        // The table rounds up to a power of two buckets. Allow a control byte per bucket, alignment and a trailing control group.
        let buckets = capacity.checked_next_power_of_two().unwrap_or(usize::MAX);
        let table = law_bytes(buckets.saturating_mul(size_of::<(usize, Entry)>() + 1).saturating_add(32));
        self.table = self.table.max(table as u64);
        self.entries.saturating_add(self.table)
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/page/page_index/charge/kani_proofs.rs"]
mod kani_proofs;
