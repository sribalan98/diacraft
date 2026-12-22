//! Read a table for a drawing wizard or a data set from bytes supplied by the caller, and write delimited text (`csv_write.rs`) into bytes the caller keeps. The caller owns
//! file selection, authorization and the bounded read or write. Workbook relationships never access the filesystem or network, and no formula is evaluated.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the serial's seconds are rounded and bounded"
)]

mod cell;
mod columns;
mod csv_write;
mod dates;
mod delimited;
mod encoding;
mod error;
mod limits;
mod range;
mod source;
mod table;
mod workbook;

pub use cell::Cell;
pub use columns::{ColumnType, PREVIEW_ROWS, Preview, headings};
pub use csv_write::{BYTE_ORDER_MARK, ELLIPSIS, MAX_FIELD_CHARS, Separator, Writer, Written, write_table};
pub use encoding::Encoding;
pub use error::Error;
pub use limits::{MAX_CELL_BYTES, MAX_CELL_STYLES, MAX_CELLS, MAX_COLUMNS, MAX_DEFINED_NAMES, MAX_ROWS, MAX_SHEETS, MAX_TABLE_TEXT_BYTES};
pub use source::{Choice, Format, MAX_INPUT_BYTES, Source, SourceKind, TextOptions};
pub use table::Table;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/data/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/data/src/lib/kani_proofs.rs"]
mod kani_proofs;
