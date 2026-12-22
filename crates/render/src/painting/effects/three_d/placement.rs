//! Where the front face of a solid goes: the page's paint, and the text, go with it.

use kurbo::{Affine, Point};

use super::{Homography, NO_TURN};

/// Where the front face of a solid goes: the page's paint, and the text, go with it.
#[derive(Clone, Debug)]
pub(crate) struct Placement {
    /// Takes a point of the flat shape, on paper, to its place on the front face: exact in a parallel or oblique view, and in perspective the
    /// straight map that fits the face best at the middle of the shape's frame.
    pub affine: Affine,
    /// In perspective, the exact map of the page.
    pub warp: Option<Homography>,
    /// Whether the front face is seen, and not edge on.
    pub shown: bool,
}

impl Placement {
    /// Where the point `p` of the page goes.
    pub(crate) fn point(&self, p: Point) -> Point {
        match &self.warp {
            Some(warp) => warp.apply(p),
            None => self.affine * p,
        }
    }

    /// Whether the face is where the flat shape is.
    pub(crate) fn is_unmoved(&self) -> bool {
        self.warp.is_none() && self.affine.as_coeffs().iter().zip(Affine::IDENTITY.as_coeffs()).all(|(a, b)| (a - b).abs() <= NO_TURN)
    }
}
