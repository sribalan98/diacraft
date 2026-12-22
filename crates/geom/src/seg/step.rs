//! A step of a row: a segment from the pen, or a jump of the pen with no mark (a gap in the stroke, a straight edge in the fill).

use kurbo::Point;

use super::Seg;

/// A step of a row: a segment from the pen, or a jump of the pen with no mark (a gap in the stroke, a straight edge in the fill).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Step {
    Seg(Seg),
    Jump(Point),
}

impl Step {
    pub(crate) fn is_finite(self) -> bool {
        match self {
            Step::Seg(seg) => seg.is_finite(),
            Step::Jump(p) => p.is_finite(),
        }
    }
}
