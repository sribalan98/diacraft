//! What may still be spent on work that a drawing can make repeat: matching selectors, or reading its elements again.

use crate::read::error::ReadError;

/// What may still be spent on work that a drawing can make repeat: matching selectors, or reading its elements again.
pub(in crate::read) struct Budget {
    pub(in crate::read) used: u64,
    max: u64,
    /// What a refusal says there was too much of.
    what: &'static str,
}

impl Budget {
    /// The budget of selector tests.
    pub(in crate::read) fn new(max: u64) -> Budget {
        Budget { used: 0, max, what: "style rule tests" }
    }

    /// The budget of the bytes read as elements are drawn.
    pub(in crate::read) fn bytes(max: u64) -> Budget {
        Budget { used: 0, max, what: "bytes of elements read over" }
    }

    pub(in crate::read) fn take(&mut self, n: u64) -> Result<(), ReadError> {
        self.used = self.used.saturating_add(n);
        if self.used > self.max {
            return Err(ReadError::TooLarge { what: self.what, limit: self.max });
        }
        Ok(())
    }
}
