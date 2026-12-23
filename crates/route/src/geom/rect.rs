//! An axis-aligned box, `x0 <= x1` and `y0 <= y1` when made by [`Rect::of`].

use super::{Point, coord_ok};

/// An axis-aligned box, `x0 <= x1` and `y0 <= y1` when made by [`Rect::of`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    /// The box through two corners, whichever way round they come.
    pub fn of(a: Point, b: Point) -> Rect {
        Rect { x0: a.x.min(b.x), y0: a.y.min(b.y), x1: a.x.max(b.x), y1: a.y.max(b.y) }
    }

    /// The box grown by `dx` on its left and right and by `dy` at its top and bottom.
    pub fn grown(&self, dx: f64, dy: f64) -> Rect {
        Rect { x0: self.x0 - dx, y0: self.y0 - dy, x1: self.x1 + dx, y1: self.y1 + dy }
    }

    /// Whether the two boxes share a point (touching counts).
    pub fn meets(&self, other: &Rect) -> bool {
        self.x0 <= other.x1 && other.x0 <= self.x1 && self.y0 <= other.y1 && other.y0 <= self.y1
    }

    /// Whether the two boxes share more than their edges.
    pub fn overlaps(&self, other: &Rect) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.y0 < other.y1 && other.y0 < self.y1
    }

    /// The box round both.
    pub fn union(&self, other: &Rect) -> Rect {
        Rect { x0: self.x0.min(other.x0), y0: self.y0.min(other.y0), x1: self.x1.max(other.x1), y1: self.y1.max(other.y1) }
    }

    /// Whether every number is finite and within [`MAX_COORD`](crate::geom::MAX_COORD) and the corners are the right way round.
    pub fn is_ok(&self) -> bool {
        coord_ok(self.x0) && coord_ok(self.y0) && coord_ok(self.x1) && coord_ok(self.y1) && self.x0 <= self.x1 && self.y0 <= self.y1
    }

    pub fn width(&self) -> f64 {
        self.x1 - self.x0
    }

    pub fn height(&self) -> f64 {
        self.y1 - self.y0
    }

    /// Whether `p` is inside the box or on its edge.
    pub fn holds(&self, p: Point) -> bool {
        self.x0 <= p.x && p.x <= self.x1 && self.y0 <= p.y && p.y <= self.y1
    }
}
