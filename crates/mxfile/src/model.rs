//! The model: a page's cells, repaired into a tree and styled, become the pages, layers, shapes, outlines, fill and groups of a [`Document`](diacraft_doc::Document).
//!
//! Two passes visit every cell once and charge it. [`walk`](passes::walk) takes the cells parents first (ids, styles, boxes, and the extent from which [`pages`](drawing::pages) makes the tiles of
//!); the connectors ([`edges`](connectors::edges)) are made next, so that the connection points they add are there for their shapes; [`shapes`](passes::shapes) then takes the cells
//! children first, so that a group holds its members when it is made. [`stencil`](figures::stencil), [`images`](figures::images), [`text`](contents::text) and [`data`](contents::data) build what a shape holds, and [`fixups`](passes::fixups)
//! what waits for the last page (a link to a later page, the count of pages).
//!
//! **The document starts as [`Document::empty`](diacraft_doc::Document::empty) with the root style of a new drawing**, which every reader's shapes are linked to, so that a cell no reader writes
//! reads the same default in each. Every cell, row and section is counted in bytes as it is made ([`cost`](passes::cost)): a shape that would pass [`Limits::max_model_bytes`](crate::Limits::max_model_bytes)
//! is refused in words, so no page of a million cells is built whole.

pub mod figures;

mod connectors;
mod contents;
mod drawing;
mod passes;

pub use connectors::arrows::nearest_end_size;
pub use connectors::edges::glue_formula;
pub use connectors::onto::{MIDDLE_X, MIDDLE_Y};

use diacraft_doc::{ForeignData, Sheet, Text};
pub(crate) use drawing::pages::{Names, page_name};
/// What the reader of inline stencils builds at most, which the writer of them holds to.
pub(crate) use figures::stencil::{ARC_ROWS, MAX_FIGURES, MAX_STENCIL_ROWS, SIZE_RANGE};
pub(crate) use passes::builder::{Builder, past_limits};
use std::sync::Arc;

use crate::report::warn;
use passes::approx::Approx;
use passes::builder::PageFacts;

/// A shape on its way to being made: what the data, text and picture stages add to (its rows, its text, a picture) before it is put together.
struct ShapeOut {
    id: u32,
    sheet: Sheet,
    text: Option<Arc<Text>>,
    foreign: Option<Arc<ForeignData>>,
    /// The rows the cell's properties became, for the fields of its text.
    props: contents::data::Props,
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/mxfile/src/model/charge_proofs.rs"]
pub(super) mod charge_proofs;
