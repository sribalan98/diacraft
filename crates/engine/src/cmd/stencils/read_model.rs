//! The model a stencil reader gave: the whole document, or the lazy file and its listing.

use std::path::PathBuf;

use diacraft_native::LazyPackage;

use crate::stencil::{self, ModelCost, OpenedStencil};

/// The masters a reader gave: the whole model, or the file's bytes and the listing made as its masters were read one at a time.
pub(super) enum ReadModel {
    Whole(Box<diacraft_doc::Document>),
    Lazy(Box<LazyPackage>, Box<stencil::Listing>),
}

impl ReadModel {
    pub(super) fn opened(self, id: String, name: String, canonical: Option<PathBuf>, size: u64, cost: ModelCost) -> OpenedStencil {
        match self {
            ReadModel::Whole(doc) => OpenedStencil::new(id, name, canonical, size, cost, *doc),
            ReadModel::Lazy(file, listing) => OpenedStencil::lazy(id, name, canonical, size, cost, *file, *listing),
        }
    }
}
