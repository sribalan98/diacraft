//! What the passes that fingerprint a model have cost a session: how many were made, the parts they made, and the items of the parts' trees, summed.

use diacraft_sheetxml::model::StampCost;

/// What the passes that fingerprint a model have cost a session: how many were made, the parts they made, and the items of the parts' trees, summed. The tests that count the work read it
/// (`Session::stamp_work`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StampWork {
    /// Passes made.
    pub passes: u64,
    /// Parts made: the document, each page and each master, for each pass.
    pub parts: u64,
    /// Items of those parts' trees.
    pub items: u64,
}

impl StampWork {
    /// This work and one pass that cost `cost`.
    #[must_use]
    pub(crate) fn with(self, cost: StampCost) -> StampWork {
        StampWork {
            passes: self.passes.saturating_add(1),
            parts: self.parts.saturating_add(cost.parts),
            items: self.items.saturating_add(cost.items),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/nativefile/stamp_work/tests.rs"]
mod tests;
