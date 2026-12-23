//! Work tallies of stencils for tests: bindings pushed on a scope, sheets compared and fingerprinted, colour-table entries examined, and steps put on the stack of the walk of kept text.

use std::cell::Cell;

thread_local! {
    /// Bindings pushed on a `Scope`'s stack, for the test that holds a copy to one pass over its declarations.
    static BINDINGS_PUSHED: Cell<usize> = const { Cell::new(0) };
    /// Sheets compared with a candidate style of the drawing.
    static SHEET_COMPARES: Cell<usize> = const { Cell::new(0) };
    /// Sheets fingerprinted for the grouping of styles by name and print.
    static SHEETS_FINGERPRINTED: Cell<usize> = const { Cell::new(0) };
    /// Colour-table entries examined by the planning of the copy.
    static COLOUR_ENTRIES_EXAMINED: Cell<usize> = const { Cell::new(0) };
    /// Steps put on the stack of the walk of kept text.
    static STEPS_PUSHED: Cell<usize> = const { Cell::new(0) };
}

/// Sets every count back to zero.
pub(crate) fn reset() {
    BINDINGS_PUSHED.with(|c| c.set(0));
    SHEET_COMPARES.with(|c| c.set(0));
    SHEETS_FINGERPRINTED.with(|c| c.set(0));
    COLOUR_ENTRIES_EXAMINED.with(|c| c.set(0));
    STEPS_PUSHED.with(|c| c.set(0));
}

/// Counts a binding pushed on the stack of a `Scope`.
pub(crate) fn binding_pushed() {
    BINDINGS_PUSHED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The bindings pushed on the stack of a `Scope`.
pub(crate) fn bindings_pushed() -> usize {
    BINDINGS_PUSHED.with(Cell::get)
}

/// Counts a sheet compared with a candidate style of the drawing.
pub(crate) fn sheet_compared() {
    SHEET_COMPARES.with(|c| c.set(c.get().saturating_add(1)));
}

/// The sheets compared with a candidate style of the drawing.
pub(crate) fn sheet_compares() -> usize {
    SHEET_COMPARES.with(Cell::get)
}

/// Counts a sheet fingerprinted.
pub(crate) fn sheet_fingerprinted() {
    SHEETS_FINGERPRINTED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The sheets fingerprinted.
pub(crate) fn sheets_fingerprinted() -> usize {
    SHEETS_FINGERPRINTED.with(Cell::get)
}

/// Counts colour-table entries examined, `entries` in all.
pub(crate) fn colour_table_examined(entries: usize) {
    COLOUR_ENTRIES_EXAMINED.with(|c| c.set(c.get().saturating_add(entries)));
}

/// The colour-table entries examined.
pub(crate) fn colour_entries_examined() -> usize {
    COLOUR_ENTRIES_EXAMINED.with(Cell::get)
}

/// Counts steps put on the stack of the walk of kept text, `steps` in all.
pub(crate) fn steps_pushed(steps: usize) {
    STEPS_PUSHED.with(|c| c.set(c.get().saturating_add(steps)));
}

/// The steps put on the stack of the walk of kept text.
pub(crate) fn steps_pushed_count() -> usize {
    STEPS_PUSHED.with(Cell::get)
}
