//! Readers for the comparison's tests.

use super::Compare;

impl Compare<'_> {
    /// The steps the comparison has taken.
    pub(crate) fn steps(&self) -> u64 {
        self.meter.steps()
    }
}
