//! The frame's size and units, and the view box, for turning quantities into cells.

use super::super::geometry::ViewBox;
use super::super::shapes::Units;
use crate::read::elements::custom::Axis;
use crate::read::elements::custom::paren;
use crate::read::values::cells::{self};

/// The frame's size and units, and the view box, for turning quantities into cells.
#[derive(Clone, Copy)]
pub(super) struct Space {
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) u: Units,
    pub(super) vb: ViewBox,
}

impl Space {
    pub(super) fn size(&self, axis: Axis) -> f64 {
        if axis == Axis::X { self.w } else { self.h }
    }

    pub(super) fn unit(&self, axis: Axis) -> Option<&'static str> {
        if axis == Axis::X { self.u.width } else { self.u.height }
    }

    pub(super) fn word(axis: Axis) -> &'static str {
        if axis == Axis::X { "Width" } else { "Height" }
    }

    /// The share of the frame a view-box value on `axis` is (y flipped).
    pub(super) fn share(&self, axis: Axis, v: f64) -> f64 {
        match axis {
            Axis::X => (v - self.vb.left) / self.vb.width,
            Axis::Y => 1.0 - (v - self.vb.top) / self.vb.height,
        }
    }

    /// The expression for the share of a quantity with expression `e` (`(<E>-<L>)/<VW>` and `1-(<E>-<T>)/<VH>`).
    pub(super) fn share_text(&self, axis: Axis, e: &str) -> String {
        let (origin, extent) = if axis == Axis::X { (self.vb.left, self.vb.width) } else { (self.vb.top, self.vb.height) };
        let inner = if origin == 0.0 { e.to_owned() } else { format!("{e}-{}", cells::number(origin).text()) };
        let part = format!("{}/{}", paren(&inner), cells::number(extent).text());
        if axis == Axis::X { part } else { format!("1-{part}") }
    }
}
