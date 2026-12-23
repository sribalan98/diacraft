//! How a point of a shape's own box is carried to the page, and back: the box's centre on the page, its size, the turn (degrees clockwise on the page) and the shape's own mirrors.

use crate::model::drawing::groups::turn;
use crate::read::geom::{Pt, Rect, clamp_px};

/// How a point of a shape's own box is carried to the page, and back: the box's centre on the page, its size, the turn (degrees clockwise on the page) and the shape's own mirrors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Xf {
    pub(in crate::model) centre: Pt,
    pub(in crate::model) w: f64,
    pub(in crate::model) h: f64,
    pub(in crate::model) rotation: f64,
    pub(in crate::model) flip: (bool, bool),
}

impl Xf {
    /// A point of the box (px from its top-left corner, y down) on the page: mirrored within the box, then turned about its centre.
    pub(in crate::model) fn to_page(self, local: Pt) -> Pt {
        let (mut x, mut y) = (local.x - self.w * 0.5, local.y - self.h * 0.5);
        if self.flip.0 {
            x = -x;
        }
        if self.flip.1 {
            y = -y;
        }
        let r = turn(Pt { x, y }, self.rotation);
        Pt { x: clamp_px(self.centre.x + r.x), y: clamp_px(self.centre.y + r.y) }
    }

    /// A point of the page as a point of the box: [`Xf::to_page`] undone.
    pub(in crate::model) fn to_local(self, page: Pt) -> Pt {
        let r = turn(Pt { x: page.x - self.centre.x, y: page.y - self.centre.y }, -self.rotation);
        let (mut x, mut y) = (r.x, r.y);
        if self.flip.0 {
            x = -x;
        }
        if self.flip.1 {
            y = -y;
        }
        Pt { x: x + self.w * 0.5, y: y + self.h * 0.5 }
    }

    /// The upright box round the turned box, on the page.
    pub(in crate::model) fn upright_box(self) -> Rect {
        let (sin, cos) = self.rotation.to_radians().sin_cos();
        let width = self.w * cos.abs() + self.h * sin.abs();
        let height = self.w * sin.abs() + self.h * cos.abs();
        Rect { x: self.centre.x - width * 0.5, y: self.centre.y - height * 0.5, width, height }
    }

    /// A direction of the page as a direction of the box: [`Xf::dir_to_page`] undone.
    pub(in crate::model) fn dir_to_local(self, dx: f64, dy: f64) -> (f64, f64) {
        let r = turn(Pt { x: dx, y: dy }, -self.rotation);
        (if self.flip.0 { -r.x } else { r.x }, if self.flip.1 { -r.y } else { r.y })
    }

    /// A direction of the box (y down) turned to the page: mirrored, then turned. A direction is a vector, so it has no centre to turn about.
    pub(in crate::model) fn dir_to_page(&self, dx: f64, dy: f64) -> (f64, f64) {
        let (x, y) = (if self.flip.0 { -dx } else { dx }, if self.flip.1 { -dy } else { dy });
        let r = turn(Pt { x, y }, self.rotation);
        (r.x, r.y)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/connectors/perimeter/xf/tests.rs"]
mod tests;
