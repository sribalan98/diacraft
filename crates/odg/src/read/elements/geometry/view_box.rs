//! A view box (`svg:viewBox`): left, top, width and height.

/// A view box (`svg:viewBox`): left, top, width and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ViewBox {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl ViewBox {
    /// A view-box point as a share of the frame, y flipped.
    pub(crate) fn share(&self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.left) / self.width, 1.0 - (y - self.top) / self.height)
    }
}
