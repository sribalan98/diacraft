//! A frame on the page: the size, the pin at its middle and the turn.

use kurbo::{Point, Vec2};

/// A frame on the page: the size, the pin at its middle and the turn.
#[derive(Clone, Copy)]
pub(in crate::read) struct Pose {
    pub width: f64,
    pub height: f64,
    pub pin: Point,
    pub angle: f64,
}

impl Pose {
    /// The corners of the frame on the page, from its lower left.
    pub(super) fn corners(&self) -> [Point; 4] {
        let (s, c) = self.angle.sin_cos();
        let (hw, hh) = (self.width / 2.0, self.height / 2.0);
        [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|(x, y)| self.pin + Vec2::new(c * x - s * y, s * x + c * y))
    }
}
