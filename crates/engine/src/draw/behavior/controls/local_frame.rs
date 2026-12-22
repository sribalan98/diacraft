//! The map from a shape's own frame (drawing units) to the page (paper inches): an affine map, the shape's and its groups' poses and the drawing scale in one.

use crate::draw::route::P;

/// The map from a shape's own frame (drawing units) to the page (paper inches): an affine map, the shape's and its groups' poses and the drawing scale in one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalFrame {
    /// The page place of the frame's (0, 0), and where its x and y unit vectors go, in paper inches.
    pub(super) origin: P,
    pub(super) ex: P,
    pub(super) ey: P,
}

impl LocalFrame {
    /// The page place, in paper inches, of a point of the shape's frame.
    pub fn to_page(&self, q: P) -> P {
        (self.origin.0 + q.0 * self.ex.0 + q.1 * self.ey.0, self.origin.1 + q.0 * self.ex.1 + q.1 * self.ey.1)
    }

    /// The point of the shape's frame at a page place (paper inches). `None` when the frame has no area on the page (a shape of no width and no height turned to a line
    /// still has its axes: only a map that folds the plane has no inverse) or the answer is not a finite number.
    pub fn to_local(&self, p: P) -> Option<P> {
        let det = self.ex.0 * self.ey.1 - self.ey.0 * self.ex.1;
        if !det.is_finite() || det.abs() < 1.0e-18 {
            return None;
        }
        let (dx, dy) = (p.0 - self.origin.0, p.1 - self.origin.1);
        let q = ((dx * self.ey.1 - dy * self.ey.0) / det, (self.ex.0 * dy - self.ex.1 * dx) / det);
        (q.0.is_finite() && q.1.is_finite()).then_some(q)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/behavior/controls/local_frame/tests.rs"]
mod tests;
