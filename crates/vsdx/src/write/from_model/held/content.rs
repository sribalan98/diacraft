//! The content of the part a page or master names, which is what a second page naming the part must have too.

use diacraft_doc::ShapeList;

/// The content of the part a page or master names, which is what a second page naming the part must have too.
#[derive(Clone, Copy)]
pub(in crate::write) struct Content<'a> {
    pub(super) shapes: &'a ShapeList,
    pub(super) connects: &'a diacraft_doc::Connects,
}

impl PartialEq for Content<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.shapes == other.shapes && self.connects == other.connects
    }
}
