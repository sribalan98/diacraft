//! The rows of a section from one `MoveTo` to the next: a run of the stroke.

use crate::write::elements::geometry::Piece;
use crate::write::elements::geometry::Pt;

/// The rows of a section from one `MoveTo` to the next: a run of the stroke.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Run {
    pub(super) start: Pt,
    pub(super) pieces: Vec<Piece>,
}

impl Run {
    fn end(&self) -> Pt {
        match self.pieces.last() {
            Some(Piece::Line(p) | Piece::Arc { to: p, .. } | Piece::Cubic { to: p, .. } | Piece::Quad { to: p, .. }) => *p,
            None => self.start,
        }
    }

    /// A run that goes on and ends where it began.
    pub(super) fn closed(&self) -> bool {
        !self.pieces.is_empty() && self.end() == self.start
    }
}
