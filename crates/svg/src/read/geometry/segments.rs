//! How many path segments may still be made.

use crate::read::error::ReadError;

/// How many path segments may still be made.
pub(in crate::read) struct Segments {
    pub used: u64,
    pub(super) max: u64,
}

impl Segments {
    pub(in crate::read) fn new(max: usize) -> Segments {
        Segments { used: 0, max: max as u64 }
    }

    pub(in crate::read) fn take(&mut self, n: u64) -> Result<(), ReadError> {
        self.used = self.used.saturating_add(n);
        if self.used > self.max {
            return Err(ReadError::TooLarge { what: "path segments", limit: self.max });
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/svg/src/read/geometry/segments/tests.rs"]
mod tests;
