//! One shape of a DiaCraft line end, drawn and sized as [`CustomEnd`](crate::painting::line::ends::CustomEnd) is: its fill and outline, the colours it keeps (`None`: the line's), and the width and cap of its outline.

use diacraft_color::Rgba;
use kurbo::{Affine, BezPath};

/// One shape of a DiaCraft line end, drawn and sized as [`CustomEnd`](crate::painting::line::ends::CustomEnd) is: its fill and outline, the colours it keeps (`None`: the line's), and the width and cap of its outline.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EndPart {
    pub fill: BezPath,
    pub stroke: BezPath,
    pub fill_color: Option<Rgba>,
    pub stroke_color: Option<Rgba>,
    /// The width of the outline, in the same units as the paths.
    pub width: f64,
    /// `LineCap`.
    pub cap: u8,
}

impl EndPart {
    /// The part sized by `factor`.
    pub(crate) fn scaled(&self, factor: f64) -> EndPart {
        let scale = Affine::scale(factor);
        EndPart { fill: scale * self.fill.clone(), stroke: scale * self.stroke.clone(), width: factor * self.width, ..self.clone() }
    }
}
