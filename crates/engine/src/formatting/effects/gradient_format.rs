//! What `shape.gradient` sets; a field left `None` is left alone.

use super::StopFormat;

/// What `shape.gradient` sets; a field left `None` is left alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GradientFormat {
    /// `Some(false)` turns the gradient off (its rows stay); anything else given turns it on.
    pub on: Option<bool>,
    /// 0 to 13.
    pub dir: Option<u8>,
    /// Degrees, clockwise from the right as seen on the page.
    pub angle: Option<f64>,
    /// A fill's `RotateGradientWithShape`.
    pub rotate_with_shape: Option<bool>,
    /// The stops, two to ten.
    pub stops: Option<Vec<StopFormat>>,
}

impl GradientFormat {
    pub fn is_empty(&self) -> bool {
        *self == GradientFormat::default()
    }
}
