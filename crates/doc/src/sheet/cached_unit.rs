//! What the write of an evaluation's result does to the `U` of the cell it writes.

use std::sync::Arc;

/// What [`CellEdit::Cached`](crate::CellEdit::Cached) does to the cell's `U`.
#[derive(Clone, Debug, PartialEq)]
pub enum CachedUnit {
    /// The cell keeps the unit it has.
    Keep,
    /// The cell takes this unit.
    Set(Arc<str>),
    /// The cell has no unit.
    Clear,
}
