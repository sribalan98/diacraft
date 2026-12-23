//! What an element's lengths are measured against: the viewport and the letter size.

use crate::read::values::Measure;

/// What an element's lengths are measured against: the viewport and the letter size.
#[derive(Clone, Copy)]
pub(in crate::read) struct Frame {
    pub width: f64,
    pub height: f64,
    pub font_size: f64,
}

impl Frame {
    pub(in crate::read) fn x(&self) -> Measure {
        Measure { percent_of: self.width, font_size: self.font_size }
    }

    pub(in crate::read) fn y(&self) -> Measure {
        Measure { percent_of: self.height, font_size: self.font_size }
    }

    /// What a radius or a line width in percent is of.
    pub(in crate::read) fn diagonal(&self) -> Measure {
        Measure { percent_of: self.width.hypot(self.height) / std::f64::consts::SQRT_2, font_size: self.font_size }
    }
}
