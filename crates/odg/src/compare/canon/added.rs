//! What the check may add to one side beyond what the side holds, in bytes: a picture a part names, and a declaration put on a child that moves out of its part's root.

use crate::error::OdgError;
use crate::limits::Limits;

/// What the check may add to one side beyond what the side holds, in bytes: a picture a part names, and a declaration put on a child that moves out
/// of its part's root. Charged before anything is made, so that a file that names one large picture a million times, or whose root binds a prefix to
/// a long address that a hundred thousand children use, is refused in words (`too_much_xml`) and not expanded. A quarter of the container's cap on
/// one part (64 MiB by default). A picture's copy is charged as the base64 it makes (four thirds of its bytes), so one picture entry of about 48 MiB
/// or more is refused however few times it is named; a flat file's own data is charged what it decodes to.
pub(super) struct Added {
    pub(super) left: u64,
    pub(super) max: u64,
}

impl Added {
    pub(super) fn of(limits: &Limits) -> Added {
        let max = limits.container.max_part_bytes / 4;
        Added { left: max, max }
    }

    /// Charges `n` bytes.
    pub(super) fn charge(&mut self, n: usize) -> Result<(), OdgError> {
        let n = n as u64;
        if n > self.left {
            return Err(OdgError::CompareCopies { max: self.max });
        }
        self.left = self.left.saturating_sub(n);
        Ok(())
    }
}
