//! What a comparison found: for each class the items that differ, and whether anything was the same content in another form.

use super::super::class::{ALL, Class};

/// What a comparison found: for each class the items that differ, and whether anything was the same content in another form.
#[derive(Clone, Debug)]
pub(crate) struct Tally {
    counts: [u64; ALL.len()],
    /// Some content is written in a form the file format holds (a unit, a formula form, a value from a style sheet, a style link as its values).
    pub as_values: bool,
}

impl Tally {
    /// Counts `n` more items of `class`.
    pub(crate) fn add(&mut self, class: Class, n: u64) {
        if let Some(slot) = self.counts.get_mut(class as usize) {
            *slot = slot.saturating_add(n);
        }
    }

    /// The items counted for `class`.
    pub(crate) fn count(&self, class: Class) -> u64 {
        self.counts.get(class as usize).copied().unwrap_or(0)
    }

    /// One more item of each class in `flags`.
    pub(crate) fn flagged(&mut self, flags: u32) {
        for class in ALL {
            if flags & class.bit() != 0 {
                self.add(class, 1);
            }
        }
    }
}

impl Default for Tally {
    fn default() -> Tally {
        Tally { counts: [0; ALL.len()], as_values: false }
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/io/check/compare/tally/kani_proofs.rs"]
mod kani_proofs;
