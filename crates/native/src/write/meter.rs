//! The memory this crate may still make: taken before a thing is made, and given back when it is let go.

use crate::error::NativeError;

/// The memory this crate may still make: taken before a thing is made, and given back when it is let go.
pub(super) struct Meter {
    pub(super) left: u64,
}

impl Meter {
    pub(super) fn take(&mut self, n: u64) -> Result<(), NativeError> {
        self.left = self.left.checked_sub(n).ok_or(NativeError::TooLarge(
            "the file needs more memory to save than is free: the drawing and the other files that are open leave no room for it",
        ))?;
        Ok(())
    }

    pub(super) fn give(&mut self, n: u64) {
        self.left = self.left.saturating_add(n);
    }
}
