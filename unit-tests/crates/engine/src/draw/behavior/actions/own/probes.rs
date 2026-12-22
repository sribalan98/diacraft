//! Test-only reads of the shortcut-menu declarations of built-in masters.

use super::{RowBehaviour, declared_rows_of, row_of};
use diacraft_doc::Document;

/// The declaration of the row `row` (in any letter case) for the shape `id` of `page`.
pub(crate) fn declared_row_of(doc: &Document, page: u32, id: u32, row: &str) -> Option<RowBehaviour> {
    row_of(&declared_rows_of(doc, page, id), row)
}
