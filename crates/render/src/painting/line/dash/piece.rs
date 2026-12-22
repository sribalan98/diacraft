//! A piece of an offset path: a line between two points, or a curve with the elements that draw it.

use kurbo::{PathEl, Point};

/// A piece of an offset path: a line between two points, or a curve with the elements that draw it.
pub(super) enum Piece {
    Line { a: Point, b: Point },
    Curve { start: Point, end: Point, els: Vec<PathEl> },
}

impl Piece {
    pub(super) fn start(&self) -> Point {
        match self {
            Piece::Line { a, .. } => *a,
            Piece::Curve { start, .. } => *start,
        }
    }

    pub(super) fn end(&self) -> Point {
        match self {
            Piece::Line { b, .. } => *b,
            Piece::Curve { end, .. } => *end,
        }
    }
}
