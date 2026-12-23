//! An axis-aligned rectangle in paper inches, `x0 <= x1` and `y0 <= y1`.

use super::P;

/// An axis-aligned rectangle in paper inches, `x0 <= x1` and `y0 <= y1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    /// The rectangle through two corners, whichever order they come in.
    pub fn of(a: P, b: P) -> Rect {
        Rect { x0: a.0.min(b.0), y0: a.1.min(b.1), x1: a.0.max(b.0), y1: a.1.max(b.1) }
    }

    /// The rectangle round these points, if there is one and every number is finite.
    pub fn round(points: &[P]) -> Option<Rect> {
        let first = points.first()?;
        let mut r = Rect { x0: first.0, y0: first.1, x1: first.0, y1: first.1 };
        for p in points {
            if !(p.0.is_finite() && p.1.is_finite()) {
                return None;
            }
            r = Rect { x0: r.x0.min(p.0), y0: r.y0.min(p.1), x1: r.x1.max(p.0), y1: r.y1.max(p.1) };
        }
        Some(r)
    }

    pub fn centre(&self) -> P {
        ((self.x0 + self.x1) / 2.0, (self.y0 + self.y1) / 2.0)
    }

    pub fn width(&self) -> f64 {
        self.x1 - self.x0
    }

    pub fn height(&self) -> f64 {
        self.y1 - self.y0
    }

    /// The rectangle grown by `d` on every side.
    pub fn grown(&self, d: f64) -> Rect {
        Rect { x0: self.x0 - d, y0: self.y0 - d, x1: self.x1 + d, y1: self.y1 + d }
    }

    pub fn meets(&self, other: &Rect) -> bool {
        self.x0 <= other.x1 && other.x0 <= self.x1 && self.y0 <= other.y1 && other.y0 <= self.y1
    }

    /// How far the point is from the rectangle: 0 inside it.
    pub fn distance_to(&self, p: P) -> f64 {
        let dx = (self.x0 - p.0).max(0.0).max(p.0 - self.x1);
        let dy = (self.y0 - p.1).max(0.0).max(p.1 - self.y1);
        dx.hypot(dy)
    }
}
