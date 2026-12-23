//! A frame: premultiplied RGBA pixels, row by row from the top, and what was left out.

use crate::frames::skips::{SkipKind, Skipped, Skips};

/// A frame: premultiplied RGBA pixels, row by row from the top, and what was left out.
#[derive(Clone, Debug, PartialEq)]
pub struct Rendered {
    /// `width * height * 4` bytes. Empty (and `width` and `height` 0) when the view was refused ([`SkipKind::ViewRefused`]); empty with the
    /// view's `width` and `height` when a newer request stopped the frame ([`Renderer::set_cancel`](crate::Renderer::set_cancel), [`SkipKind::Cancelled`]).
    pub rgba_premul: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// What the frame left out or drew by a stand-in, by kind, each with how many and the first of them in words. Empty for a frame that
    /// drew everything as the specification says.
    pub skipped: Vec<Skipped>,
}

impl Rendered {
    pub(crate) fn refused(first: String) -> Rendered {
        let mut skips = Skips::default();
        skips.note(SkipKind::ViewRefused, || first);
        Rendered { rgba_premul: Vec::new(), width: 0, height: 0, skipped: skips.into_list() }
    }

    /// How many were left out or drawn by a stand-in, of one kind.
    pub fn count(&self, kind: SkipKind) -> usize {
        self.skipped.iter().filter(|s| s.kind == kind).map(|s| s.count).sum()
    }
}
