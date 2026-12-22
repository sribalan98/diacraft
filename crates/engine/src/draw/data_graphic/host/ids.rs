//! The ids a page gives next: one above the highest it holds and above `above`.

use std::collections::HashSet;

use super::super::saved;
use crate::draw::Problem;

/// The ids a page gives next: one above the highest it holds and above `above`.
pub(super) struct Ids {
    pub(super) next: u32,
    /// The suffixes of the `visDGField` rows the drawing holds, and those this drawing gives.
    pub(super) suffixes: HashSet<u32>,
}

impl Ids {
    /// The lowest suffix of a `visDGField` row that no data graphic of the drawing has; it is taken.
    pub(super) fn suffix(&mut self) -> u32 {
        saved::lowest_free(&mut self.suffixes)
    }

    /// Takes `count` ids in a row and gives the first.
    pub(super) fn take(&mut self, count: usize) -> Result<u32, Problem> {
        let first = self.next.checked_add(1);
        let last = u32::try_from(count).ok().and_then(|n| self.next.checked_add(n));
        match (first, last) {
            (Some(first), Some(last)) => {
                self.next = last;
                Ok(first)
            }
            _ => Err(Problem::failed("no shape ids are left on the page")),
        }
    }
}
