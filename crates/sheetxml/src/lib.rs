//! DiaCraft's ShapeSheet XML codec: the `Cell`, `Section` and `Row` elements of a sheet, read into the document model and written back, for the
//! VSDX package (`diacraft-vsdx`) and the OpenDocument one (`diacraft-odg`).
//!
//! It is the one place that knows which attribute is a cell's formula, which a row's index and what a cell with text inside it keeps, so that the
//! two formats cannot disagree: [`read`] reads sheets through a [`SheetReader`], [`build`] and [`patch`] write them back, [`delta`] says what a
//! writer that writes only what differs must write, [`passthrough`] keeps what the model has no field for, and [`ns`] says which elements are a
//! sheet's own. The format keeps its package, parts, shapes, text and pictures, hands these modules the elements that are sheets, and hears of
//! trouble through its own [`Diagnostics`]. [`model`] is a codec of another kind, the whole document as exact XML in DiaCraft's namespace: it
//! shares the sheet's element names and none of the formats' reading rules, which are not exact. Every byte read is hostile: a budget is paid
//! before what it pays for is stored, and only the copy of an unknown element recurses, bounded by the container's XML depth.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod limits;
pub mod model;
pub(crate) mod sheet;

#[cfg(not(test))]
mod fault;

pub use limits::{Caps, LimitError, LimitKind};
pub use sheet::build;
pub use sheet::delta;
pub use sheet::delta::{CellDelta, SectionDelta, SheetDelta, cells_delta, sheet_delta};
pub use sheet::diag;
pub use sheet::diag::{Diagnostics, Warnings};
pub use sheet::ns;
pub use sheet::ns::{Scope, UNBOUND, Vocabulary};
pub use sheet::passthrough;
pub use sheet::patch;
pub use sheet::patch::PatchError;
pub use sheet::price;
pub use sheet::read;
pub use sheet::read::{Cx, LookaheadHook, SHARING_ENTRY_BYTES, SheetReader, SheetStats, SheetTally, Took, UnitsMet, style_link};

#[cfg(test)]
#[path = "../../../unit-tests/crates/sheetxml/src/lib/fault.rs"]
mod fault;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/sheetxml/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/sheetxml/src/lib/kani_proofs.rs"]
mod kani_proofs;
