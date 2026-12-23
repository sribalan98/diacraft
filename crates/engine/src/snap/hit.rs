//! One thing the subject snapped to.

use super::{Anchor, Axis, Extension, P, Target};

/// One thing the subject snapped to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub target: Target,
    /// The axis the subject was pulled along: `None` for a hit on a place, which pulled both, and for a hit on a line that is not along an axis (see `normal`).
    pub axis: Option<Axis>,
    /// The line a hit is on when it is not along a page axis, a side of a turned shape or a slanted guide: the angle of its normal `n`, in radians within `[0, π)`.
    /// Then `axis` and `at` are `None` and `line` is the line's offset along that normal (`n · p` for the points `p` of the line, `n = (cos normal, sin normal)`). A side of a
    /// shape turned 30 degrees along its own y axis has a normal of 120 degrees and runs along 30. `None` for a line along an axis and for a place.
    pub normal: Option<f64>,
    /// Where the line is (an axis hit), in paper inches along `axis`; for a hit on a place, its x.
    pub line: f64,
    /// For a hit on a place: where it is.
    pub at: Option<P>,
    pub anchor: Anchor,
    /// The shape it snapped to (or the guide).
    pub shape: Option<u32>,
    /// For a connection point: its number from 0.
    pub point: Option<u32>,
    /// For an alignment, how far along the line the aid reaches: from where to where, on the other axis, in paper inches. For a spacing, the gap
    /// between the shape and the subject along the axis, once snapped.
    pub span: Option<(f64, f64)>,
    /// For a spacing, the size of the equal gap.
    pub gap: Option<f64>,
    /// For an extension line or an extension point: which of the thirteen it is.
    pub extension: Option<Extension>,
}

impl Hit {
    /// Whether the hit is on a place, which pulled both axes at once: it has no axis and no line along a direction of its own.
    pub fn is_place(&self) -> bool {
        self.axis.is_none() && self.normal.is_none()
    }
}
