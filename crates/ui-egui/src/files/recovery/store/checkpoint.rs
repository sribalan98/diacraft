//! One of the two copies a recovery slot keeps, first or second, and the names of its files.

use super::{DRAWING, INFO, OTHER_DRAWING, OTHER_INFO};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Checkpoint {
    First,
    Second,
}

impl Checkpoint {
    pub(super) fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::First => (DRAWING, INFO),
            Self::Second => (OTHER_DRAWING, OTHER_INFO),
        }
    }

    pub(super) fn alternate(self) -> Self {
        match self {
            Self::First => Self::Second,
            Self::Second => Self::First,
        }
    }

    pub(super) fn byte(self) -> u8 {
        match self {
            Self::First => b'0',
            Self::Second => b'1',
        }
    }

    /// The pair the byte of an `active` marker names: `0` the first, `1` the second, and any other byte none (a marker is read from disk, so it may hold anything).
    pub(super) fn of_byte(byte: u8) -> Option<Self> {
        match byte {
            b'0' => Some(Self::First),
            b'1' => Some(Self::Second),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/files/recovery/store/checkpoint/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/files/recovery/store/checkpoint/kani_proofs.rs"]
mod kani_proofs;
