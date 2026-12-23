//! From the units of a picture's frame to the pixels of the viewport its shapes are made in.

use diacraft_metafile as mf;
use diacraft_svg::shapes::PX_PER_IN;
use kurbo::Rect;

use crate::draw::MAX_COORD;

use super::super::Place;

/// From the units of a picture's frame to the pixels of the viewport its shapes are made in.
#[derive(Clone, Copy)]
pub(super) struct Map {
    pub(super) x: f64,
    pub(super) y: f64,
    /// Pixels of paper to a frame unit, for the lengths that are no geometry: the smaller of the two ways.
    pub(super) lengths: f64,
    /// Viewport pixels to a pixel of paper.
    pub(super) scale: f64,
}

impl Map {
    pub(super) fn new(picture: &mf::Picture, place: Place) -> Option<Map> {
        let (x, y) = (place.image.0 / picture.width, place.image.1 / picture.height);
        let map = Map { x: x * PX_PER_IN, y: y * PX_PER_IN, lengths: x.min(y) / place.per_inch * PX_PER_IN, scale: place.per_inch };
        [map.x, map.y, map.lengths, map.scale].iter().all(|n| n.is_finite() && *n > 0.0).then_some(map)
    }

    /// Whether what is drawn within `bounds` of the frame is within what a drawing holds.
    pub(super) fn reaches(&self, bounds: Rect) -> bool {
        let most = MAX_COORD / 2.0 * PX_PER_IN;
        [bounds.x0 * self.x, bounds.x1 * self.x, bounds.y0 * self.y, bounds.y1 * self.y].iter().all(|n| n.abs() <= most)
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/group/convert_group/metafile/map/tests.rs"]
mod tests;
