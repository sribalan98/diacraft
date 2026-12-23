//! A subpath flattened: its points and the length along it to each.

use kurbo::Point;

/// A subpath flattened: its points and the length along it to each.
pub(super) struct Polyline {
    pub(super) points: Vec<Point>,
    pub(super) at: Vec<f64>,
}

impl Polyline {
    pub(super) fn length(&self) -> f64 {
        self.at.last().copied().unwrap_or(0.0)
    }

    /// Whether the line ends where it starts, so that the whole of it has no chord.
    pub(super) fn closes(&self) -> bool {
        matches!((self.points.first(), self.points.last()), (Some(a), Some(b)) if a.distance(*b) <= 1.0e-12)
    }

    /// The point `s` along the line.
    pub(super) fn at(&self, s: f64) -> Point {
        let i = self.at.partition_point(|d| *d < s);
        if i == 0 {
            return self.points.first().copied().unwrap_or(Point::ZERO);
        }
        match (self.points.get(i - 1), self.points.get(i), self.at.get(i - 1), self.at.get(i)) {
            (Some(a), Some(b), Some(da), Some(db)) if db > da => a.lerp(*b, ((s - da) / (db - da)).clamp(0.0, 1.0)),
            _ => self.points.last().copied().unwrap_or(Point::ZERO),
        }
    }
}
