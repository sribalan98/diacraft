//! The styles that references have found, in the order of the first reference to each.

use std::cell::Cell;

/// The places, in the list of a [`super::StyleSet`], of the styles a reference found, in the order the first of each did.
#[derive(Default)]
pub(super) struct Found(Cell<Vec<usize>>);

impl Found {
    /// Notes the first reference to the style at `at`.
    pub(super) fn note(&self, at: usize) {
        let mut all = self.0.take();
        all.push(at);
        self.0.set(all);
    }

    /// How many styles were found so far.
    pub(super) fn count(&self) -> usize {
        let all = self.0.take();
        let count = all.len();
        self.0.set(all);
        count
    }

    /// Takes out the styles found after the first `from`.
    pub(super) fn take_after(&self, from: usize) -> Vec<usize> {
        let mut all = self.0.take();
        let after = all.split_off(from.min(all.len()));
        self.0.set(all);
        after
    }
}
