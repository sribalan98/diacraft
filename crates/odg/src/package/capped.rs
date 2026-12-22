//! Warnings of one kind, the first `most` named and the rest counted.

use crate::error::Warning;

/// Warnings of one kind, the first `most` named and the rest counted.
pub(super) struct Capped {
    pub(super) named: Vec<Warning>,
    pub(super) more: usize,
    most: usize,
}

impl Capped {
    pub(super) fn new(most: usize) -> Capped {
        Capped { named: Vec::new(), more: 0, most }
    }

    pub(super) fn push(&mut self, warning: impl FnOnce() -> Warning) {
        if self.named.len() < self.most {
            self.named.push(warning());
        } else {
            self.more = self.more.saturating_add(1);
        }
    }
}
