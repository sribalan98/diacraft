//! One leg of a wire, level or upright, with its ends in order.

use crate::geom::{Point, Rect};

/// One leg of a wire, level or upright, with its ends in order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Leg {
    pub wire: u32,
    pub a: Point,
    pub b: Point,
    pub level: bool,
    pub glued: [Option<u32>; 2],
}

impl Leg {
    pub(crate) fn rect(&self) -> Rect {
        Rect { x0: self.a.x, y0: self.a.y, x1: self.b.x, y1: self.b.y }
    }
}
