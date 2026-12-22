//! A shape an end names: what its outline and its rows are measured with.

use crate::model::connectors::perimeter::{self, Outline, Xf};
use crate::model::figures::outlines::Family;
use crate::read::cells::Cell;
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
    /// The cell's box as the file draws it, for a shape whose frame `direction` turns: `xf` is that frame, and the sides a `portConstraint` names are the box's.
    pub(super) cell_xf: Option<Xf>,
}

impl<'a> Tgt<'a> {
    /// The outline of the shape in its own box. A group's outline is built mirrored, a shape's mirror is in [`Xf`].
    pub(super) fn outline(&self) -> Outline {
        let flip = if self.group { (self.style.flag(Key::FlipH), self.style.flag(Key::FlipV)) } else { (false, false) };
        perimeter::outline(self.family, self.style, self.xf.w, self.xf.h, flip)
    }
}
