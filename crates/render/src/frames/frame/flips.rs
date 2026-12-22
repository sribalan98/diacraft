//! The flips of the shapes above a shape, one bit for each axis: a shape flipped on an axis toggles it, so two flips of one axis cancel.

use diacraft_doc::SheetRef;

use crate::cells::read::Cx;

/// The flips of the shapes above a shape, one bit for each axis: a shape flipped on an axis toggles it, so two flips of one axis cancel.
///
/// A shape's own flip is cancelled for its text by its own text transform. A flip of a group above it has
/// no such second place to cancel in, so the walk carries these bits down and the text path cancels them in the block's frame
/// (`text.rs`; text is mirrored by none of the flips above it).
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct Flips {
    pub x: bool,
    pub y: bool,
}

impl Flips {
    /// These flips and then `other`'s.
    pub(crate) fn then(self, other: Flips) -> Flips {
        Flips { x: self.x != other.x, y: self.y != other.y }
    }

    /// The flips a shape's own cells say.
    pub(crate) fn of(cx: &Cx<'_, '_>, at: &SheetRef) -> Flips {
        Flips { x: cx.flag(at, "FlipX", false), y: cx.flag(at, "FlipY", false) }
    }
}
