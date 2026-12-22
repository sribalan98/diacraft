//! A point.

use super::SAME;

/// A point. In an [`Outline`](crate::generators::icons::svg::Outline) it is a share of the view box: x to the right from its left edge, y **up** from its bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

impl Pt {
    pub(super) fn new(x: f64, y: f64) -> Pt {
        Pt { x, y }
    }

    pub(super) fn near(self, other: Pt) -> bool {
        (self.x - other.x).abs() <= SAME && (self.y - other.y).abs() <= SAME
    }

    /// The reflection of `self` in `centre`.
    pub(super) fn mirrored(self, centre: Pt) -> Pt {
        Pt::new(2.0 * centre.x - self.x, 2.0 * centre.y - self.y)
    }
}
