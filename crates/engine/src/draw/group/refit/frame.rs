//! A group's frame in its own parent's: the size, the pin and the local pin, and the pose that carries a point of the group's frame to its parent's.

use diacraft_doc::SheetRef;

use crate::draw::arrange::Rect;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;

use super::FRAME_TOLERANCE;

/// A group's frame in its own parent's: the size, the pin and the local pin, and the pose that carries a point of the group's frame to its parent's.
pub(super) struct Frame {
    pub(super) size: P,
    pub(super) pose: Pose,
}

impl Frame {
    pub(super) fn of(reader: &Reader<'_>, sheet: &SheetRef) -> Frame {
        Frame { size: (reader.number(sheet, "Width"), reader.number(sheet, "Height")), pose: reader.pose(sheet) }
    }

    /// Whether the frame is the box `rect` of its members, which are in the group's own frame, whose pin is at the middle.
    pub(super) fn is_the_box(&self, rect: &Rect) -> bool {
        let near = |a: f64, b: f64| (a - b).abs() <= FRAME_TOLERANCE;
        near(rect.x0, 0.0)
            && near(rect.y0, 0.0)
            && near(rect.x1, self.size.0)
            && near(rect.y1, self.size.1)
            && near(self.pose.loc.0, self.size.0 / 2.0)
            && near(self.pose.loc.1, self.size.1 / 2.0)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/group/refit/frame/tests.rs"]
mod tests;
