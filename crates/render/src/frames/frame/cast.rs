//! One piece of the shadow of a line's marks, on paper.

use kurbo::{BezPath, Rect};

/// One piece of the shadow of a line's marks, on paper.
pub(super) enum Cast {
    /// A path to fill, by the odd-crossings rule when the flag is set.
    Fill(BezPath, bool),
    Stroke(BezPath, kurbo::Stroke),
}

impl Cast {
    /// The box of what is painted, in paper inches, for the cost of a blurred layer.
    pub(super) fn bounds(&self) -> Rect {
        match self {
            Cast::Fill(path, _) => path.control_box(),
            Cast::Stroke(path, pen) => path.control_box().inflate(pen.width, pen.width),
        }
    }
}
