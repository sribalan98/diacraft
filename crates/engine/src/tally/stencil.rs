//! Work tallies of stencils as shipped: nothing is counted.

/// Counts a binding pushed on the stack of a `Scope`.
pub(crate) fn binding_pushed() {}

/// Counts a sheet compared with a candidate style of the drawing.
pub(crate) fn sheet_compared() {}

/// Counts a sheet fingerprinted.
pub(crate) fn sheet_fingerprinted() {}

/// Counts colour-table entries examined, `entries` in all.
pub(crate) fn colour_table_examined(_entries: usize) {}

/// Counts steps put on the stack of the walk of kept text, `steps` in all.
pub(crate) fn steps_pushed(_steps: usize) {}
