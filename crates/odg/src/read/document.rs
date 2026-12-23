//! The document around the shapes: pages, master pages and background pages (`pages.rs`), layers (`layers.rs`), a page's comments (`comments.rs`),
//! and a flat `.fodg` read as the package that holds the same elements (`flat.rs`). The read of a package (`read.rs`) and of a flat drawing both
//! build the document's pages here, after the styles, with the shapes of each page read by `elements/shapes.rs`.

pub(crate) mod comments;
pub(super) mod flat;
pub(crate) mod layers;
pub(super) mod pages;
