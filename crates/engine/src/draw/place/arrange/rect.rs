//! The box on the page that holds some points: (left, bottom, right, top).

use crate::draw::Problem;
use crate::draw::route::P;

/// The box on the page that holds some points: (left, bottom, right, top).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::draw) struct Rect {
    pub(in crate::draw) x0: f64,
    pub(in crate::draw) y0: f64,
    pub(in crate::draw) x1: f64,
    pub(in crate::draw) y1: f64,
}

impl Rect {
    pub(in crate::draw) fn of(points: impl IntoIterator<Item = P>) -> Result<Rect, Problem> {
        let mut rect: Option<Rect> = None;
        for p in points {
            if !(p.0.is_finite() && p.1.is_finite()) {
                return Err(Problem::failed("a shape's box is not a number"));
            }
            rect = Some(match rect {
                None => Rect { x0: p.0, y0: p.1, x1: p.0, y1: p.1 },
                Some(r) => Rect { x0: r.x0.min(p.0), y0: r.y0.min(p.1), x1: r.x1.max(p.0), y1: r.y1.max(p.1) },
            });
        }
        rect.ok_or_else(|| Problem::failed("there is nothing to take the box of"))
    }

    pub(in crate::draw) fn middle(&self) -> P {
        ((self.x0 + self.x1) / 2.0, (self.y0 + self.y1) / 2.0)
    }
}
