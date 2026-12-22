//! A solid of the scene: its own box (hundredths of a millimetre) and the map of its own terms.

use super::Map;
use crate::write::splice::shapes::scene_turn::V3;
use crate::write::splice::shapes::scene_turn::corners;
use crate::write::splice::shapes::scene_turn::extent3;

/// A solid of the scene: its own box (hundredths of a millimetre) and the map of its own terms.
#[derive(Clone, Debug)]
pub(crate) struct Solid {
    pub(super) lo: V3,
    pub(super) hi: V3,
    pub(super) map: Map,
}

impl Solid {
    /// The solid's own box carried by its own terms and boxed again upright.
    pub(super) fn world_box(&self) -> Option<(V3, V3)> {
        extent3(corners(self.lo, self.hi).into_iter().map(|c| self.map.apply(c)))
    }
}
