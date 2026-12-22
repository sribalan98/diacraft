//! The differences the content check found in a part: the first ones shown, and the count of all.

use super::{Difference, Found, label};

/// Most differences a [`ContentDiff`](crate::canon::ContentDiff) lists; the count goes on past it.
pub const MAX_SHOWN: usize = 200;

#[derive(Default)]
pub(super) struct Sink {
    pub(super) shown: Vec<Difference>,
    pub(super) count: u64,
    pub(super) part: String,
}

impl Sink {
    pub(super) fn add(&mut self, found: Found, path: impl FnOnce() -> String) {
        self.count = self.count.saturating_add(1);
        if self.shown.len() < MAX_SHOWN {
            self.shown.push(Difference { part: self.part.clone(), path: path(), found });
        }
    }

    pub(super) fn part_only(&mut self, found: Found, name: Option<&str>) {
        self.part = label(name.unwrap_or_default());
        self.add(found, String::new);
    }
}
