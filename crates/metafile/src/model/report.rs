//! What was not drawn in full: for each [`Detail`] how many times, and the first in words.

use super::Detail;

/// What was not drawn in full: for each [`Detail`] how many times, and the first in words. The first of them (the lowest) is the one
/// names; the others are kept for the words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    entries: Vec<(Detail, usize, String)>,
}

impl Report {
    /// Notes one occurrence. `first` is built only the first time.
    pub fn note(&mut self, detail: Detail, first: impl FnOnce() -> String) {
        self.note_n(detail, 1, first);
    }

    pub fn note_n(&mut self, detail: Detail, n: usize, first: impl FnOnce() -> String) {
        if n == 0 {
            return;
        }
        match self.entries.iter_mut().find(|(d, _, _)| *d == detail) {
            Some((_, count, _)) => *count = count.saturating_add(n),
            None => {
                // Into its place, not pushed and sorted: this function is written out for every closure that calls it, and a sort here would be too.
                let at = self.entries.partition_point(|(d, _, _)| *d < detail);
                self.entries.insert(at, (detail, n, first()));
            }
        }
    }

    /// The detail names: the first of the list that occurred.
    pub fn first(&self) -> Option<Detail> {
        self.entries.first().map(|(d, _, _)| *d)
    }

    /// Every detail that occurred, with its count and the first in words, in the report's order.
    pub fn entries(&self) -> &[(Detail, usize, String)] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn count(&self, detail: Detail) -> usize {
        self.entries.iter().find(|(d, _, _)| *d == detail).map_or(0, |(_, n, _)| *n)
    }

    /// Takes in another report's entries (a nested metafile's).
    pub(crate) fn absorb(&mut self, other: Report) {
        for (detail, n, first) in other.entries {
            self.note_n(detail, n, || first);
        }
    }
}
