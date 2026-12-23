//! A point on the page.

use super::{Dir, coord_ok};

/// A point on the page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    /// Whether both numbers are finite and within [`MAX_COORD`](crate::geom::MAX_COORD).
    pub fn is_ok(&self) -> bool {
        coord_ok(self.x) && coord_ok(self.y)
    }

    /// The point `d` along `way` from this one.
    pub fn moved(&self, way: Dir, d: f64) -> Point {
        let (dx, dy) = way.vector();
        Point { x: self.x + dx * d, y: self.y + dy * d }
    }
}
