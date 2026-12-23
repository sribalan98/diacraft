//! The box round what a page draws, in units of the diagram.

use crate::model::Point;
use crate::raw::Bounds;

/// The box round what a page draws, in units of the diagram.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Extent {
    /// The least and the greatest x and y. `None` when nothing is in it yet.
    pub(super) held: Option<(Point, Point)>,
}

impl Extent {
    pub(crate) fn take(&mut self, (x, y): Point) {
        let (least, most) = self.held.unwrap_or(((x, y), (x, y)));
        self.held = Some(((least.0.min(x), least.1.min(y)), (most.0.max(x), most.1.max(y))));
    }

    pub(crate) fn take_box(&mut self, bounds: &Bounds) {
        self.take((bounds.x, bounds.y));
        self.take((bounds.x + bounds.width, bounds.y + bounds.height));
    }

    /// The box as one, when something with a width and a height is in it.
    pub(crate) fn bounds(&self) -> Option<Bounds> {
        let ((x, y), (right, bottom)) = self.held?;
        (right > x && bottom > y).then_some(Bounds { x, y, width: right - x, height: bottom - y })
    }
}
