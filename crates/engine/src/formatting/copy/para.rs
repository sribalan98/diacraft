//! A paragraph, or the part of one the range covers.

use super::super::Align;
use super::Piece;

/// A paragraph, or the part of one the range covers.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Para {
    pub(super) align: Align,
    pub(super) rtl: bool,
    pub(super) pieces: Vec<Piece>,
}

impl Para {
    /// The side the lines stand on. `HorzAlign` 0 is the start of a line, which is the right of a right-to-left one, and 2 its end.
    pub(super) fn side(&self) -> Align {
        match (self.align, self.rtl) {
            (Align::Left, true) => Align::Right,
            (Align::Right, true) => Align::Left,
            (align, _) => align,
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/copy/para/kani_proofs.rs"]
mod kani_proofs;
