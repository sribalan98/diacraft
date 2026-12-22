//! A box in drawing units: the corner at the left and the foot, and the size.

/// A box in drawing units: the corner at the left and the foot, and the size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Box4 {
    pub(super) left: f64,
    pub(super) bottom: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

impl Box4 {
    pub(super) fn top(self) -> f64 {
        self.bottom + self.height
    }
}
