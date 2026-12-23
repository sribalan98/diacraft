//! Which of the reference's cells holds a part's margin.

use crate::stencil::swimlane::FRAME_MARGIN_ROW;
use crate::stencil::swimlane::LANE_MARGIN_ROW;

/// Which of the reference's cells holds a part's margin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::draw::container) enum MarginCell {
    /// A cross-functional frame's `User.visMargins`: the length the Margins menu marks.
    Frame,
    /// A lane's `User.msvSDContainerMargin`, which takes the frame's length.
    Lane,
}

impl MarginCell {
    /// The `User` row that holds it.
    pub(in crate::draw::container) fn row(self) -> &'static str {
        match self {
            MarginCell::Frame => FRAME_MARGIN_ROW,
            MarginCell::Lane => LANE_MARGIN_ROW,
        }
    }
}
