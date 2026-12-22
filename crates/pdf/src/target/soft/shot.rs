//! The picture to be made of a blur.

use kurbo::{Affine, Rect};

/// The picture to be made of a blur.
pub(super) struct Shot {
    /// Paper inches to the picture's samples.
    pub(super) from_paper: Affine,
    /// Where it lies, in points.
    pub(super) place: Rect,
    pub(super) width: u16,
    pub(super) height: u16,
}

impl Shot {
    pub(super) fn samples(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}
