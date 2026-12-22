//! What a page may still spend on path commands and coordinate pairs.

use crate::error::OdgError;

/// What a page may still spend on path commands and coordinate pairs.
pub(crate) struct Budget {
    pub left: usize,
    pub max: usize,
    /// What was spent, for the read's work count.
    pub spent: usize,
}

impl Budget {
    pub(crate) fn new(max: usize) -> Budget {
        Budget { left: max, max, spent: 0 }
    }

    pub(crate) fn take(&mut self, n: usize) -> Result<(), OdgError> {
        self.left = self.left.checked_sub(n).ok_or(OdgError::TooComplex { what: "path commands in one page", max: self.max as u64 })?;
        self.spent = self.spent.saturating_add(n);
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/geometry/budget/tests.rs"]
mod tests;
