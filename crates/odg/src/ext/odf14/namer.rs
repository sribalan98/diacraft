//! The names a style's list styles hold, and the next number to try for one given.

use std::collections::HashSet;

/// The names a style's list styles hold, and the next number to try for one given.
pub(super) struct Namer<'a> {
    pub(super) taken: &'a mut HashSet<String>,
    pub(super) next: u64,
}

impl Namer<'_> {
    pub(super) fn give(&mut self) -> String {
        loop {
            let candidate = format!("DiaCraft_20_list_20_{}", self.next);
            self.next = self.next.saturating_add(1);
            if self.taken.insert(candidate.clone()) {
                return candidate;
            }
        }
    }
}
