//! How the places turn.

use crate::draw::route::P;

/// How the places turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A quarter turn clockwise.
    Right,
    /// A quarter turn counter-clockwise.
    Left,
    /// Mirrored left to right.
    FlipHorizontal,
    /// Mirrored top to bottom.
    FlipVertical,
}

impl Way {
    /// Whether this way mirrors (Flip Diagram) and does not turn (Rotate Diagram).
    pub fn is_flip(self) -> bool {
        matches!(self, Way::FlipHorizontal | Way::FlipVertical)
    }

    /// Where the vector `v` points after the gesture (y goes up the page).
    pub(super) fn turned(self, (x, y): P) -> P {
        match self {
            Way::Right => (y, -x),
            Way::Left => (-y, x),
            Way::FlipHorizontal => (-x, y),
            Way::FlipVertical => (x, -y),
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/relayout/turn/way/kani_proofs.rs"]
mod kani_proofs;
