//! A text that grows within a cap of bytes.

use super::WriteError;

/// A text that grows within a cap of bytes.
pub(super) struct Capped {
    pub(super) out: String,
    pub(super) cap: usize,
}

impl Capped {
    pub(super) fn check(&self) -> Result<(), WriteError> {
        if self.out.len() > self.cap { Err(WriteError::TooLarge(self.cap)) } else { Ok(()) }
    }
}
