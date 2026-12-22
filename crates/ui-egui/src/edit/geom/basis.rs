//! A shape's own frame laid on the page, in paper inches: where the corner at (0, 0) of its own frame is on the page, the page directions of its two axes (unit vectors, which a turn and a flip carry), and its size along them.

use super::P;

/// A shape's own frame laid on the page, in paper inches: where the corner at (0, 0) of its own frame is on the page, the page directions of
/// its two axes (unit vectors, which a turn and a flip carry), and its size along them. A shape that is neither turned nor flipped has its
/// lower-left corner for `origin` and the page's own axes. **A handle drag works in this frame** (`docs/commands/shapes.md`):
/// `shape.resize` takes the page place of the corner at (0, 0) and the width and height along the axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basis {
    pub origin: P,
    pub ex: P,
    pub ey: P,
    pub w: f64,
    pub h: f64,
}

impl Basis {
    /// A point of the page in the frame: how far along each axis from `origin`.
    pub fn to_local(&self, p: P) -> P {
        let d = (p.0 - self.origin.0, p.1 - self.origin.1);
        (d.0 * self.ex.0 + d.1 * self.ex.1, d.0 * self.ey.0 + d.1 * self.ey.1)
    }

    /// A point of the frame on the page.
    pub fn to_page(&self, q: P) -> P {
        (self.origin.0 + q.0 * self.ex.0 + q.1 * self.ey.0, self.origin.1 + q.0 * self.ex.1 + q.1 * self.ey.1)
    }

    /// The box of the shape in its own frame: (0, 0) to (width, height).
    pub(crate) fn local_box(&self) -> (P, P) {
        ((0.0, 0.0), (self.w, self.h))
    }

    /// The four corners of a box of the frame on the page, going round it from its lower left.
    pub fn corners_of(&self, lo: P, hi: P) -> [P; 4] {
        [self.to_page(lo), self.to_page((hi.0, lo.1)), self.to_page(hi), self.to_page((lo.0, hi.1))]
    }

    /// The frame of a shape from its four corners on the page, in the order of its own frame (0,0), (w,0), (w,h), (0,h). `None` for a box
    /// with no width or no height, which has no frame to work in.
    pub(crate) fn of_corners(corners: &[P; 4]) -> Option<Basis> {
        let [c0, c1, _, c3] = *corners;
        let (dx, dy) = ((c1.0 - c0.0, c1.1 - c0.1), (c3.0 - c0.0, c3.1 - c0.1));
        let (w, h) = (dx.0.hypot(dx.1), dy.0.hypot(dy.1));
        if !(w > 1.0e-9 && h > 1.0e-9 && w.is_finite() && h.is_finite()) {
            return None;
        }
        Some(Basis { origin: c0, ex: (dx.0 / w, dx.1 / w), ey: (dy.0 / h, dy.1 / h), w, h })
    }
}
