//! A frame: the part that holds it, and the shapes from the outermost group to the shape itself.

use diacraft_doc::{Owner, ShapeRef, SheetRef};

/// A frame: the part that holds it, and the shapes from the outermost group to the shape itself. A page or master sheet has none.
#[derive(Clone, Debug)]
pub(super) struct Frame {
    pub(super) owner: Owner,
    pub(super) shapes: Vec<ShapeRef>,
}

impl Frame {
    /// The frame of the parent: the group, or the page for a top-level shape. A page is its own parent.
    pub(super) fn parent(&self) -> Frame {
        let mut shapes = self.shapes.clone();
        shapes.pop();
        Frame { owner: self.owner, shapes }
    }

    pub(super) fn sheet(&self) -> SheetRef {
        match self.shapes.last() {
            Some(s) => SheetRef::Shape(s.clone()),
            None => match self.owner {
                Owner::Page(id) => SheetRef::Page(id),
                Owner::Master(id) => SheetRef::Master(id),
            },
        }
    }
}
