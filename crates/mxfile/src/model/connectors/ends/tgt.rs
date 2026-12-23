//! A shape an end names: what its outline and its rows are measured with.

use crate::model::connectors::perimeter::{self, Outline, Xf};
use crate::model::figures::outlines::Family;
use crate::read::cells::Cell;
use crate::read::geom::{Pt, Rect, clamp_px};
use crate::style::{Key, Style};

/// A shape an end names: what its outline and its rows are measured with.
pub(super) struct Tgt<'a> {
    pub(super) index: usize,
    pub(super) id: u32,
    pub(super) cell: &'a Cell,
    pub(super) style: &'a Style,
    pub(super) family: Family,
    pub(super) group: bool,
    pub(super) xf: Xf,
    /// The cell's box on the page before its rotation, as draw.io's routers have it.
    pub(super) rect: Rect,
}

impl<'a> Tgt<'a> {
    /// The place draw.io takes for the centre of the shape at a right-angle end (S-R58): the centre of its box, moved along the page by `routingCenterX` and `routingCenterY`
    /// of the box's width and height before its rotation.
    pub(super) fn routing_centre(&self) -> Pt {
        let (at, share) = (self.rect.centre(), |key| self.style.num(key).unwrap_or(0.0));
        Pt { x: clamp_px(at.x + share(Key::RoutingCenterX) * self.rect.width), y: clamp_px(at.y + share(Key::RoutingCenterY) * self.rect.height) }
    }

    /// The outline of the shape in its own box. A group's outline is built mirrored, a shape's mirror is in [`Xf`].
    pub(super) fn outline(&self) -> Outline {
        perimeter::outline(self.family, self.style, self.xf.w, self.xf.h, self.style.group_flip(self.group))
    }
}
