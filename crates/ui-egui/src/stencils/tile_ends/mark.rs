//! One line end: its pieces, and how far from the vertex the line stops (0 for an open mark).

use super::Piece;

/// One line end: its pieces, and how far from the vertex the line stops (0 for an open mark).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Mark {
    pub(super) pieces: Vec<Piece>,
    pub(super) stop: f64,
}

impl Mark {
    /// How far back from the vertex the mark reaches, and how far the line stops: the longer of the two, for the room two marks take.
    pub(super) fn room(&self) -> f64 {
        let reach = self.pieces.iter().flat_map(|p| p.points().iter().map(|q| q.0)).fold(0.0_f64, f64::max);
        reach.max(self.stop)
    }

    /// Whether the rearmost closed piece, at whose back the line stops, is solid: the line then runs [`OVERLAP`](super::OVERLAP) under it.
    pub(super) fn solid_back(&self) -> bool {
        let back = |p: &Piece| p.points().iter().map(|q| q.0).fold(f64::MIN, f64::max);
        let rearmost = self.pieces.iter().filter(|p| !matches!(p, Piece::Open(_))).max_by(|a, b| back(a).total_cmp(&back(b)));
        matches!(rearmost, Some(Piece::Solid(_)))
    }
}
