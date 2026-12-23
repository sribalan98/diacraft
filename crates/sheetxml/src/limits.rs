//! The caps of reading sheets, and the error of passing one.
//!
//! The document model has caps of its own for one sheet (`diacraft_doc::MAX_CELLS_PER_CONTAINER`, `MAX_SECTIONS_PER_SHEET`,
//! `MAX_ROWS_PER_SECTION`, `MAX_NAME_BYTES`), and a reader built on this crate can only lower the budgets below, never raise a model cap.
//! The budgets are the caller's, and they are summed over the **whole document** and not over one sheet: a file of ten thousand shapes that
//! each hold the most cells a sheet may is far past what any one sheet's cap allows. Every cap is checked **before** what it counts is
//! stored, and a file past one is refused whole (`LimitError`); nothing is truncated.

mod limit_error;
mod limit_kind;

pub use limit_error::LimitError;
pub use limit_kind::LimitKind;

/// The budgets of a document, summed over every sheet read: the caller's choice, and each is checked before what it pays for is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps {
    /// Cells, summed over every sheet of the document.
    pub cells: usize,
    /// XML items kept, summed over every part of the document: each element the reader models or keeps (a cell, a row, a shape, an unknown
    /// element and everything in it), each attribute on one, and each text, comment or instruction it keeps.
    pub items: usize,
    /// Formula nodes the document may parse, summed. A formula the budget cannot afford is kept as text with its cached value, and counted.
    pub formula_nodes: usize,
}
