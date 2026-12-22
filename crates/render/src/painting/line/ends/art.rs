//! One line end's art.

use super::{Paint, Piece};

/// One line end's art.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Art {
    pub(super) pieces: Vec<Piece>,
    /// How far from the vertex the shaft stops, in `S`; 0 for an open mark, whose stroke runs on to the vertex.
    pub(super) stop: f64,
}

impl Art {
    /// Whether the rearmost closed part, whose back the shaft stops at, is solid: an opaque line then overlaps it.
    pub(super) fn solid_back(&self) -> bool {
        let mut rearmost: Option<(f64, Paint)> = None;
        for piece in &self.pieces {
            if let Piece::Closed(form, paint) = piece {
                let back = form.back();
                if rearmost.is_none_or(|(farthest, _)| back > farthest) {
                    rearmost = Some((back, *paint));
                }
            }
        }
        rearmost.is_some_and(|(_, paint)| paint == Paint::Solid)
    }
}
