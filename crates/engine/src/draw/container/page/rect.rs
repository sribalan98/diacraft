//! A box on the page, sides parallel to its axes.

/// A box on the page, sides parallel to its axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    /// The middle of the box: in it whatever its sides, the sides of a box past half the largest number too (their sum would pass it).
    pub(crate) fn centre(&self) -> (f64, f64) {
        (self.x0.midpoint(self.x1), self.y0.midpoint(self.y1))
    }

    pub(crate) fn width(&self) -> f64 {
        self.x1 - self.x0
    }

    pub(crate) fn height(&self) -> f64 {
        self.y1 - self.y0
    }

    pub(in crate::draw::container) fn area(&self) -> f64 {
        self.width() * self.height()
    }

    /// Whether the point is in the box, its edges included.
    pub(crate) fn contains(&self, (x, y): (f64, f64)) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }

    pub(crate) fn union(self, other: Rect) -> Rect {
        Rect { x0: self.x0.min(other.x0), y0: self.y0.min(other.y0), x1: self.x1.max(other.x1), y1: self.y1.max(other.y1) }
    }

    /// Whether every side of `other` is within this box (a tolerance of a millionth, for the arithmetic of a recalculation).
    pub(crate) fn holds(&self, other: &Rect) -> bool {
        const EPS: f64 = 1.0e-6;
        other.x0 >= self.x0 - EPS && other.y0 >= self.y0 - EPS && other.x1 <= self.x1 + EPS && other.y1 <= self.y1 + EPS
    }
}
