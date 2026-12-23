//! Reading a ShapeSheet: the sections, rows and cells of a shape, a page, a master, a style or the document, as the ShapeSheet window shows them and
//! as `sheet.read`, `sheet.cell`, `sheet.sections` and `sheet.evaluate` answer (
//! `docs/commands/sheet.md`).
//!
//! The window calls this module directly on the session's document, and the queries are JSON over the same functions; nothing here writes. [`Place`]
//! names a sheet. [`Outline`] is its sections in the window's order with the keys of their rows and their lines, built with no
//! cell resolved (`show.rs` decides which groups show, in the order,
//! `diacraft_doc::DISPLAY_ORDER`). [`read_lines`] resolves the cells of a window of lines, and [`evaluate`] tries a text on a sheet. **Budgets**,
//! each held by a test to a count and never a time: [`MAX_LINES_PER_READ`] lines a read, [`MAX_FORMULA_CHARS`] characters a cell's text,
//! [`MAX_ANSWER_BYTES`] of text an answer, [`MAX_OUTLINE_LINES`] lines an outline, and [`EVALUATE_STEPS`] steps of the evaluator a dry run.

mod cell;
mod eval;
mod lines;
mod outline;
mod show;
mod target;
mod text;

pub use cell::{CellView, FromView, Origin};
pub use eval::{Dry, Fault, evaluate};
pub use lines::{Line, LineKind, Lines, RowView, read_lines};
pub use outline::{Counts, Options, Outline, SectionInfo, Slot, ViewError, line_at};
pub use target::{Place, Target};
pub use text::CellValue;

pub(crate) use cell::{Ctx, class_word, read_eval_ctx, respell, view};
pub(crate) use eval::cut_text;
pub(crate) use eval::fault_of;
pub(crate) use lines::row_key_json;
pub(crate) use outline::{label_of, name_of};
pub(crate) use text::{default_at, is_sketch_percent, kind_word};

/// The most lines one read gives: `count` is from 1 to this.
pub const MAX_LINES_PER_READ: usize = 2_000;

/// The lines a read gives when it is not told.
const DEFAULT_LINES: usize = 200;

/// The most characters of a formula, a value or a shown text a read gives of one cell; `truncated` says it was cut, and `sheet.cell` gives the whole.
pub const MAX_FORMULA_CHARS: usize = 4_096;

/// The most text an answer holds, in bytes as accounted: a read stops after the line that passes it, with `more`.
pub const MAX_ANSWER_BYTES: usize = 8 * 1024 * 1024;

/// The most lines an outline lists: a section past it lists the rows that fit and a line that says how many are not listed.
pub const MAX_OUTLINE_LINES: u64 = 1_000_000;

/// The most steps of the evaluator a dry run takes.
pub const EVALUATE_STEPS: u64 = 200_000;

/// The most sections a read may be asked for by name.
pub(super) const MAX_SECTION_NAMES: usize = 256;

/// `count` of a read: a whole number from 1 to [`MAX_LINES_PER_READ`], or the default when it is left out. `None` for a number outside them.
pub(super) fn read_count(count: Option<u64>) -> Option<usize> {
    match count {
        None => Some(DEFAULT_LINES),
        Some(n) if (1..=MAX_LINES_PER_READ as u64).contains(&n) => usize::try_from(n).ok(),
        Some(_) => None,
    }
}
