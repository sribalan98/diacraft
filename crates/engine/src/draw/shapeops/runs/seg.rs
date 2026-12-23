//! One segment of a run: a straight line to a point, or one cubic Bezier with its two control points and its end.

use kurbo::Point;

/// One segment of a run: a straight line to a point, or one cubic Bezier with its two control points and its end. Its start is where the segment before it ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::draw::shapeops) enum Seg {
    Line(Point),
    Cubic(Point, Point, Point),
    /// A circular arc to the point (only Fit Curve makes one): `bow` is how far the arc's middle stands from the chord's, positive to the right of the way of travel.
    Arc {
        to: Point,
        bow: f64,
    },
}

impl Seg {
    pub(in crate::draw::shapeops) fn end(&self) -> Point {
        match *self {
            Seg::Line(p) | Seg::Cubic(_, _, p) | Seg::Arc { to: p, .. } => p,
        }
    }
}
