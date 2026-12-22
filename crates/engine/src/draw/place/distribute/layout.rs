//! Where a distribution puts the shapes: in order along the axis, the line of each (see [`Span::key`]) and, for even gaps, the sizes of the boxes before it.

use super::{Span, Way};
use crate::draw::arrange::SAME_PLACE;

/// Where a distribution puts the shapes: in order along the axis, the line of each (see [`Span::key`]) and, for even gaps, the sizes of the boxes before it.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::draw) struct Layout {
    pub(in crate::draw) order: Vec<Span>,
    /// The line of each shape of `order` once placed, in drawing units.
    pub(in crate::draw) keys: Vec<f64>,
    /// The sizes of the boxes before each shape of `order` added up: all 0 along the edges, where the sizes do not count.
    pub(in crate::draw) before: Vec<f64>,
}

impl Layout {
    /// The distance each shape that is not in place moves, along the axis, in the order of the shapes: the first and the last never do.
    pub(super) fn shifts(&self, way: Way) -> Vec<(u32, f64)> {
        self.order
            .iter()
            .zip(&self.keys)
            .filter_map(|(s, key)| {
                let by = key - s.key(way);
                (by.abs() > SAME_PLACE).then_some((s.id, by))
            })
            .collect()
    }
}
