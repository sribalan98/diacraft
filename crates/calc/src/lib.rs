//! DiaCraft recalculation: an evaluator of ShapeSheet formulas over the document model, and an oracle that scores it against the values the reference
//! app saved in a file.
//!
//! The spec is the language, where a formula runs: on the inheritor and the `functions-*.md`
//! batches; every choice they leave open is a named constant in [`rules`] or says "project rule" where it is made. [`Evaluator`] works one cell or one
//! expression out ([`evaluate`] in one call); [`recalc_all`] scores every formula cell of a document against its saved `V` and `E` ([`RecalcReport`], salted
//! by [`recalc_all_salted`]); [`commit`] and [`commit_changed`] write results back, the second for what an edit changed and the cells that read it
//! (`docs/recalculation.md`). An action cell runs only through [`action_calls`], a function the evaluator does not have is [`Value::Unsupported`] (the saved
//! value stands), and a `SETF` writes only through a commit (`eval/calls/setf.rs`). Every node and cell read costs a step of the [`Budget`], nothing recurses
//! on the length of a chain of cells, and nothing reads a clock, a file or a thread (the web build compiles it).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod maths;
pub mod rules;

mod action;
mod compare;
mod eval;
mod facts;
pub(crate) mod functions;
pub(crate) mod propagate;
mod recalc;
mod row_numbers;
mod salt;
#[cfg(not(test))]
mod tally;
#[cfg(not(any(test, feature = "test-support")))]
mod test_support;
pub(crate) mod theme;

pub use action::{ActionCalls, ActionWrites, action_calls};
pub use eval::calls::registry::function_names;
pub use eval::calls::setf::sheet_can_hold;
pub use eval::dry_runs::entry::{EvalResult, Evaluated, evaluate_text, evaluate_text_with};
pub use eval::dry_runs::expressions::{Evaluation, Expression, is_action_function, knows_function};
pub use eval::reading::cells::{CellEval, CellKind};
pub use eval::reading::chain::answering_cells;
pub use eval::references::locate::Locator;
pub use eval::references::parts::PartNames;
pub use eval::references::refs::{MAX_REFERENCE_BYTES, RefError, cell_address, name_and_id, reference_name, shape_name_of};
pub use eval::references::row_names::spell_row;
pub use eval::references::row_refs;
pub use eval::references::shapes::master_stem;
pub use eval::values::store::{Encoded, decode, encode, iso_to_serial, serial_to_iso};
pub use eval::values::strnum::{format_number, parse_decimal, read_quantity};
pub use eval::values::value::{CellError, Constructor, ConstructorKind, Point, Rgb, Value};
pub use eval::{
    Budget, CellAddress, Clock, EvalCtx, EvalOptions, EvalStats, Evaluator, FileInfo, OperandMode, ScratchAllowance, SetfMode, with_scratch_allowance,
};
pub use functions::field_text::{
    Worker, clock_at, colour_as_number, field_picture, field_text, field_text_within, inherited_parts, inherited_text, inherited_text_with,
    saved_field_text, saved_field_text_within, utc_iso,
};
pub use functions::measure::Fonts;
pub use propagate::changes::{Changes, Since, changes_between, changes_between_with};
pub use propagate::commit::{CommitReport, Scope, commit, commit_changed, commit_changed_with, commit_in, commit_scratch_estimate, write_value};
pub use propagate::heirs::read_off_the_pages;
pub use propagate::index::{MAX_KEPT_BYTES, ReaderIndex};
pub use propagate::master_literal::{holds_new_literal, refresh_inherited_literals, update_master_literal_caches};
pub use propagate::pages::{PageNames, commit_changed_across, masters_are_named};
pub use propagate::unit_write::cached_unit;
pub use propagate::write_through::{SetatrefTarget, setatref_target};
pub use recalc::{
    Calculator, Difference, DifferenceKind, FunctionScore, Native, NotFormulas, RecalcReport, SheetPlace, Skipped, ValueClass, class_of, recalc_all,
    recalc_all_salted, recalc_all_using, recalc_all_with,
};
pub use salt::{MAX_MISSES_KEPT, RealSalt, SaltClass, SaltMiss, SaltPolicy, SaltTally};
pub use test_support::work;

use diacraft_doc::Document;
pub(crate) use functions::field_text::MAX_INHERITED_FIELDS;

/// Works out the cell `at`: [`Evaluator::evaluate`] on a new evaluator of `doc`. A caller that works out many cells keeps an
/// [`Evaluator`], which builds the document's lookups once.
pub fn evaluate(doc: &Document, at: &CellAddress, ctx: &mut EvalCtx) -> Value {
    Evaluator::new(doc, ctx).evaluate(at)
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/calc/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/calc/src/lib/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../unit-tests/crates/calc/src/lib/tally.rs"]
mod tally;
