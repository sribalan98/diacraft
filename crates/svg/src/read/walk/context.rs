//! What an element stands in: the style and the map it inherits, and what its percentages are of.

use kurbo::Affine;

use crate::read::geometry::Frame;
use crate::read::style::Style;

/// What an element stands in: the style and the map it inherits, and what its percentages are of.
#[derive(Clone)]
pub(in crate::read) struct Context {
    pub style: Style,
    /// From the element's parent's user units to viewport pixels.
    pub map: Affine,
    pub frame: Frame,
}

impl Context {
    /// The frame with the letter size of `style`.
    pub(in crate::read) fn frame_of(&self, style: &Style) -> Frame {
        Frame { font_size: style.font_size, ..self.frame }
    }
}
