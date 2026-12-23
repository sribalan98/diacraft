//! Counts what a copy visits against what it may.

use super::Refusal;

/// Counts what a copy visits against what it may.
#[derive(Clone, Copy)]
pub(super) struct Meter {
    pub(super) used: usize,
    pub(super) budget: usize,
}

impl Meter {
    pub(super) fn charge(&mut self, n: usize) -> Result<(), Refusal> {
        self.used = self.used.saturating_add(n);
        if self.used > self.budget { Err(Refusal::TooBig) } else { Ok(()) }
    }
}
