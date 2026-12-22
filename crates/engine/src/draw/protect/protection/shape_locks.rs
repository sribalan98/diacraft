//! The locks of one shape, in the order of [`Lock::ALL`]: on or off.

use super::Lock;

/// The locks of one shape, in the order of [`Lock::ALL`]: on or off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ShapeLocks {
    pub id: u32,
    pub on: [bool; 25],
}

impl ShapeLocks {
    /// Whether `lock` is on.
    pub(crate) fn is_on(&self, lock: Lock) -> bool {
        Lock::ALL.iter().position(|l| *l == lock).and_then(|i| self.on.get(i)).copied().unwrap_or(false)
    }
}
