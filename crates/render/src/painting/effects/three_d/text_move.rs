//! How the text of a turned shape goes: with its face, or kept flat at the place its block's middle is seen.

use std::borrow::Cow;

use crate::lettering::text::TextBlock;

use super::Placement;

/// How the text of a turned shape goes: with its face, or kept flat at the place its block's middle is seen.
#[derive(Clone, Debug)]
pub(crate) struct TextMove {
    pub place: Placement,
    pub keep_flat: bool,
}

impl TextMove {
    /// The block `block` as the turn places it: `None` when it is not seen (its face is edge on or turned away, and it is not kept flat).
    pub(crate) fn of<'a>(&self, block: &'a TextBlock) -> Option<Cow<'a, TextBlock>> {
        if self.place.is_unmoved() {
            return Some(Cow::Borrowed(block));
        }
        if self.keep_flat {
            let middle = block.middle();
            let by = self.place.point(middle) - middle;
            return (by.x.is_finite() && by.y.is_finite()).then(|| Cow::Owned(block.shifted(by)));
        }
        if !self.place.shown {
            return None;
        }
        Some(Cow::Owned(block.carried(self.place.affine, self.place.warp.clone())))
    }
}
