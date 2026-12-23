//! Reading cells to draw them: the saved value, found by inheritance, and nothing recalculated.
//!
//! **Draw what was saved**: a cell's `V` stands, found by inheritance through the
//! document's [`Resolver`]. A few readings need more than the saved text, and each is narrow ([`Cx`]):
//!
//! * the seven `Text Transform` cells and the two picture size cells that a file leaves out read a printed formula, a cell's name and a factor;
//! * a value that is the marker `Themed` is asked of the theme;
//! * a cell with a formula and no value saved anywhere on the way (`holds_unsaved_formula`), or whose value is a master's or a style's beside
//!   a call that answers for the shape (`INSTANCE_ANSWERED_CALLS`), has its formula worked out on the shape, and the answer
//!   is kept. Nothing else is evaluated: a cell with a value of its own stands as saved.

mod allowance;
mod cx;
mod quiet;

pub(crate) use allowance::Allowance;
pub(crate) use cx::Cx;
pub(crate) use quiet::Quiet;

use std::sync::Arc;

use diacraft_calc::EvalCtx;
use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, Document, ShapeRef, SheetRef};

/// The steps `calc` may spend on the themed cells of one reading that is no frame: the cells of a shape or a page. A frame has [`Limits::max_theme_steps`](crate::Limits::max_theme_steps).
pub(crate) const READING_STEPS: u64 = 4_000_000;

/// The steps `calc` may spend, **beside** those of the themed cells and not out of them, on the cells a frame of the window reads that hold a formula and no saved value
/// ([`Limits::max_unsaved_steps`](crate::Limits::max_unsaved_steps)). A
/// `THEMEVAL()` is 25 steps and each shape that follows a style of them has an answer of its own for each cell it reads: a page of 30,000 shapes that read seven is
/// five million, which the steps of the themed cells (and a formula that drew its steps from them) would have spent on the first 23,000, leaving the rest to the defaults.
/// The clock of a window's frame (`Limits::frame_time`) is what bounds the time; this bounds what an export that has no clock can be asked to work out.
pub const UNSAVED_STEPS: u64 = 32_000_000;

/// What a cell holds, read for drawing ([`read_cell`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    /// No value anywhere on the way: the caller's default applies.
    Missing,
    /// A number.
    Num(f64),
    /// A colour.
    Color(Rgba),
    /// A text.
    Text(Arc<str>),
}

/// The state `calc`'s evaluator borrows for a reading that is no frame.
pub(crate) fn eval_ctx() -> EvalCtx {
    Allowance::of_reading().themed_ctx()
}

/// The sheet of a shape.
pub(crate) fn sheet_of(shape: &ShapeRef) -> SheetRef {
    SheetRef::Shape(shape.clone())
}

/// What the cell at `addr` of `sheet` reads as in a frame's picture, read as the renderer reads a cell it draws from: its saved value, found by inheritance, and for a cell that holds a
/// formula and no value saved anywhere on the way what the formula works out to, **with the steps of a frame** ([`UNSAVED_STEPS`]). A caller that reads cells outside a frame uses it to
/// read one the way the picture does (the tests that hold the readers of the edit commands to the picture do), where it needs no table of answers kept from one cell to the next: each call
/// starts from nothing.
pub fn read_cell(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> Val {
    read_cell_within(doc, sheet, addr, UNSAVED_STEPS)
}

/// [`read_cell`] with `steps` for the cells that hold a formula and no saved value: past them the cell reads as it did before there were any (a formula that is not worked out reads as a
/// cell that holds none, the root style's value for a shape's cell that it holds: `Resolver::root_standin`).
pub fn read_cell_within(doc: &Document, sheet: &SheetRef, addr: &CellAddr, steps: u64) -> Val {
    let mut ctx = eval_ctx();
    Cx::new(doc, &mut ctx).with_unsaved_steps(steps).val(sheet, addr)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/render/src/cells/read/tests.rs"]
mod tests;
