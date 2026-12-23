//! The frame of a 2-D shape now, in the terms the held frame is judged by: the image of its centre on the page (inches, y up), its size, the turn of the frame as the file says it and whether the map flips it.

use crate::write::markup::lengths::same;
use crate::write::model::shapes_as_read::Was;
use crate::write::model::shapes_as_read::held_frame;

/// The frame of a 2-D shape now, in the terms the held frame is judged by: the image of its centre on the page (inches, y up), its size, the turn of the frame as the file says it and
/// whether the map flips it.
pub(super) struct Now {
    pub(super) centre: (f64, f64),
    pub(super) size: (f64, f64),
    pub(super) angle: f64,
    pub(super) flipped: bool,
}

impl Now {
    /// Whether the held frame of a 2-D shape is the one the shape has: `Same`, a translation of it, or neither.
    pub(super) fn against(&self, held: &[(String, String)], height: f64) -> Was {
        let Some(read) = held_frame(held) else { return Was::Changed };
        let size = same(read.size.0, self.size.0) && same(read.size.1, self.size.1);
        let turn = (read.angle - self.angle).abs() <= 1e-9 && read.flipped == self.flipped && !read.sheared;
        if !(size && turn) {
            return Was::Changed;
        }
        let (rx, ry) = (read.centre.0, height - read.centre.1);
        if same(rx, self.centre.0) && same(ry, self.centre.1) { Was::Same } else { Was::Moved(self.centre.0 - rx, -(self.centre.1 - ry)) }
    }
}
