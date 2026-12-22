//! Readers for the meter's tests.

use super::Meter;

impl Meter {
    /// The steps taken.
    pub(crate) fn steps(&self) -> u64 {
        self.steps.get()
    }
}
