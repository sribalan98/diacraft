//! Work tallies for tests: the characters `shown` looked at, the resolvers a page made and the counts of what the formatting commands do, each a bound that does not depend on the speed of the machine.

use std::cell::Cell;

use crate::formatting::Kind;

thread_local! {
    /// The characters of the text `shown` has looked at, for the test that holds a huge text to a count.
    static WALKED: Cell<usize> = const { Cell::new(0) };
    /// The resolvers `Planner::shape` made: counted, so that a test holds the locks' lookup to one resolver for the page.
    static RESOLVERS_MADE: Cell<usize> = const { Cell::new(0) };
    /// The passes over a section's rows that took rows out.
    static SECTION_PASSES: Cell<usize> = const { Cell::new(0) };
    /// The rows planned whole by `Edits::set_row`.
    static ROWS_SET: Cell<usize> = const { Cell::new(0) };
    /// The cells to be taken out that were looked at to find one.
    static REMOVALS_LOOKED_AT: Cell<usize> = const { Cell::new(0) };
    /// The rows of `Character` and of `Paragraph` whose cells were read for a range (`shape.formatting` with `start` and `end`).
    static RUN_ROWS_READ: Cell<usize> = const { Cell::new(0) };
    static PARA_ROWS_READ: Cell<usize> = const { Cell::new(0) };
    /// The parts of a text visited by the reading of a range, for runs and for paragraphs.
    static RUN_PARTS_SCANNED: Cell<usize> = const { Cell::new(0) };
    static PARA_PARTS_SCANNED: Cell<usize> = const { Cell::new(0) };
    /// The times a default face was asked of the font database (`face.rs`).
    static DEFAULTS_LOOKED_UP: Cell<usize> = const { Cell::new(0) };
    /// The issues read to count what each rule raised.
    static ISSUES_LOOKED_AT: Cell<usize> = const { Cell::new(0) };
    /// The rules put into the index an answer looks rules up in.
    static RULES_INDEXED: Cell<usize> = const { Cell::new(0) };
}

/// Sets every count back to zero.
pub(crate) fn reset() {
    ISSUES_LOOKED_AT.with(|c| c.set(0));
    RULES_INDEXED.with(|c| c.set(0));
    WALKED.with(|c| c.set(0));
    RESOLVERS_MADE.with(|c| c.set(0));
    SECTION_PASSES.with(|c| c.set(0));
    ROWS_SET.with(|c| c.set(0));
    REMOVALS_LOOKED_AT.with(|c| c.set(0));
    RUN_ROWS_READ.with(|c| c.set(0));
    PARA_ROWS_READ.with(|c| c.set(0));
    RUN_PARTS_SCANNED.with(|c| c.set(0));
    PARA_PARTS_SCANNED.with(|c| c.set(0));
    DEFAULTS_LOOKED_UP.with(|c| c.set(0));
}

/// Counts a character of the text `shown` has looked at.
pub(crate) fn text_walked() {
    WALKED.with(|c| c.set(c.get() + 1));
}

/// The characters `shown` has looked at.
pub(crate) fn walked() -> usize {
    WALKED.with(Cell::get)
}

/// Counts a resolver made for a page.
pub(crate) fn resolver_made() {
    RESOLVERS_MADE.with(|c| c.set(c.get() + 1));
}

/// The resolvers made for a page.
pub(crate) fn resolvers_made() -> usize {
    RESOLVERS_MADE.with(Cell::get)
}

/// Counts a row planned whole by `Edits::set_row`.
pub(crate) fn row_set() {
    ROWS_SET.with(|c| c.set(c.get() + 1));
}

/// Counts `n` cells to be taken out that were looked at to find one.
pub(crate) fn removals_looked_at(n: usize) {
    REMOVALS_LOOKED_AT.with(|c| c.set(c.get().saturating_add(n)));
}

/// The cells looked at by the look-ups of the cells to be taken out.
pub(crate) fn removals_looked() -> usize {
    REMOVALS_LOOKED_AT.with(Cell::get)
}

/// Counts a pass over a section's rows that took rows out.
pub(crate) fn section_pass() {
    SECTION_PASSES.with(|c| c.set(c.get() + 1));
}

pub(crate) fn defaults_looked_up() -> usize {
    DEFAULTS_LOOKED_UP.with(Cell::get)
}

/// One default face asked of the font database.
pub(crate) fn default_looked_up() {
    DEFAULTS_LOOKED_UP.with(|c| c.set(c.get() + 1));
}

pub(crate) fn section_passes() -> usize {
    SECTION_PASSES.with(Cell::get)
}

pub(crate) fn rows_set() -> usize {
    ROWS_SET.with(Cell::get)
}

pub(crate) fn run_rows_read() -> usize {
    RUN_ROWS_READ.with(Cell::get)
}

pub(crate) fn para_rows_read() -> usize {
    PARA_ROWS_READ.with(Cell::get)
}

pub(crate) fn run_parts_scanned() -> usize {
    RUN_PARTS_SCANNED.with(Cell::get)
}

/// One part visited by the reading of a range.
pub(crate) fn scanned(kind: Kind) {
    let counter = match kind {
        Kind::Run => &RUN_PARTS_SCANNED,
        Kind::Paragraph => &PARA_PARTS_SCANNED,
    };
    counter.with(|c| c.set(c.get() + 1));
}

/// One row read for a range.
pub(crate) fn row_read(kind: Kind) {
    let counter = match kind {
        Kind::Run => &RUN_ROWS_READ,
        Kind::Paragraph => &PARA_ROWS_READ,
    };
    counter.with(|c| c.set(c.get() + 1));
}

/// Counts an issue read to count what each rule raised.
pub(crate) fn issue_looked_at() {
    ISSUES_LOOKED_AT.with(|c| c.set(c.get() + 1));
}

/// The issues read to count what each rule raised.
pub(crate) fn issues_looked_at() -> usize {
    ISSUES_LOOKED_AT.with(Cell::get)
}

/// Counts a rule put into the index an answer looks rules up in.
pub(crate) fn rule_indexed() {
    RULES_INDEXED.with(|c| c.set(c.get() + 1));
}

/// The rules put into an answer's index.
pub(crate) fn rules_indexed() -> usize {
    RULES_INDEXED.with(Cell::get)
}
