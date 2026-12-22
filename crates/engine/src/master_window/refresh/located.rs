//! An instance of the master: its page and the places on the way down to it.

use diacraft_doc::{Owner, ShapeRef};

/// An instance of the master: its page and the places on the way down to it.
#[derive(Clone, Debug)]
pub(in crate::master_window) struct Located {
    pub page: u32,
    pub path: Vec<u32>,
}

impl Located {
    pub(super) fn at(&self) -> ShapeRef {
        ShapeRef { owner: Owner::Page(self.page), path: self.path.clone() }
    }
}
