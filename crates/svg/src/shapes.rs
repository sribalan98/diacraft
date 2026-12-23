//! The maker of editable shapes from a flat drawing: outlines, labels and groups in the pixels of a viewport (y down, [`PX_PER_IN`] to the page's inch) become ShapeSheet shapes that hold
//! every cell of their look.
//!
//! [`crate::read`] makes the shapes of an SVG with it, and the engine's Convert to Group those of a metafile picture, so that both give the same kind of
//! shape. [`Builder::make`] makes the shape of one item, [`document_of`] puts shapes on a page.

pub use crate::read::build::{Builder, PX_PER_IN, document_of};
pub use crate::read::geometry::rules_differ;
pub use crate::read::scene::{Alt, Axes, Colour, GroupItem, Ink, Item, Letters, Line, Measured, Paint, Run, ShapeItem, TextItem, TextLine};
pub use crate::read::style::Anchor;

#[cfg(test)]
#[path = "../../../unit-tests/crates/svg/src/shapes/tests.rs"]
mod tests;
