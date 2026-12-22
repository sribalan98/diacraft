//! What the drawing of one shape needs to know about it.

use diacraft_doc::{ShapeRef, SheetRef};
use kurbo::Affine;

use crate::cells::layers::LayerColour;

use super::PageCtx;

/// What the drawing of one shape needs to know about it.
pub(crate) struct ShapeCtx<'p> {
    pub(super) page: &'p PageCtx,
    pub(crate) at: ShapeRef,
    pub(crate) sheet: SheetRef,
    /// The shape's frame to paper inches.
    pub(crate) to_paper: Affine,
    pub(super) depth: usize,
    pub(super) layer: Option<LayerColour>,
}

impl<'p> ShapeCtx<'p> {
    /// The page's scale: paper inches to a drawing unit.
    pub(crate) fn page_scale(&self) -> f64 {
        self.page.scale
    }

    /// The same shape, its frame taken to paper inches by `to_paper`: a turned face.
    pub(crate) fn placed(&self, to_paper: Affine) -> ShapeCtx<'p> {
        ShapeCtx { page: self.page, at: self.at.clone(), sheet: self.sheet.clone(), to_paper, depth: self.depth, layer: self.layer }
    }
}
