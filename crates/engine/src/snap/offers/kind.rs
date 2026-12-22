//! What an offer is of.

use super::super::extend::Extension;
use super::super::{Strength, Target};

/// What an offer is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::snap) enum Kind {
    /// A shape extension line (`extend.rs`).
    Extension(Extension),
}

impl Kind {
    /// What a hit on it is told as.
    pub(super) fn target(self) -> Target {
        match self {
            Kind::Extension(kind) if kind.is_place() => Target::ExtensionPoint,
            Kind::Extension(_) => Target::Extension,
        }
    }

    /// How far it pulls, in screen pixels.
    pub(super) fn pull(self, strength: &Strength) -> u16 {
        match self {
            Kind::Extension(_) => strength.extensions,
        }
    }
}
