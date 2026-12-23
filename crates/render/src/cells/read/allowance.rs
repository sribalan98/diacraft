//! What one walk of a page may spend on the cells that are worked out, and how many of them it keeps.

use diacraft_calc::rules::MAX_LOOK_ANSWERS;
use diacraft_calc::{Budget, EvalCtx, EvalOptions, OperandMode};

use crate::frames::limits::{Limits, MAX_THEME_STEPS_PER_SHAPE, MAX_UNSAVED_STEPS_PER_SHAPE};

/// The most cells whose reading one walk keeps beside those the evaluator keeps by look: the seven cells that each of 65,000 shapes reads, about 80 MB of them. It is what a table of half a million
/// places takes (seven in eight of them), and one more would double the table.
pub(crate) const MAX_KEPT_CELLS: usize = (1 << 19) / 8 * 7;

/// What one walk of a page may spend on the cells that are worked out, and how many of them it keeps.
///
/// **A share of a parallel walk has its part of each** (`share.rs`), so that all shares together spend and hold no more than the walk in order may; a share that has too little of any sends the page
/// to that walk, and the picture is the same on any number of threads.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Allowance {
    /// The steps for the themed cells.
    pub theme_steps: u64,
    /// The steps for the cells that hold a formula and no saved value.
    pub unsaved_steps: u64,
    /// The memory that each of the two evaluators may hold, as `calc` accounts it: about 1.4 million cells worked out, for the walk in order.
    pub bytes: u64,
    /// The looks the evaluator keeps, and as many answers of the theme.
    pub theme_answers: usize,
    /// The cells whose reading is kept beside those.
    pub cells: usize,
}

impl Allowance {
    /// What the walk of a page in order has under `limits`.
    pub(crate) fn of_frame(limits: &Limits) -> Allowance {
        Allowance { theme_steps: limits.max_theme_steps, unsaved_steps: limits.max_unsaved_steps, ..Allowance::of_reading() }
    }

    /// What a reading that is no frame has: the cells of a shape or a page.
    pub(super) fn of_reading() -> Allowance {
        Allowance {
            theme_steps: super::READING_STEPS,
            unsaved_steps: super::UNSAVED_STEPS,
            bytes: Budget::DEFAULT_BYTES,
            theme_answers: MAX_LOOK_ANSWERS,
            cells: MAX_KEPT_CELLS,
        }
    }

    /// The context that the themed cells are worked out in, with the steps of the first shape ([`Cx::with`](super::Cx::with) has the rest). `Cached`: a cell that such a formula reads is read as
    /// saved, which is all a themed cell's formula needs (it names no cell).
    pub(crate) fn themed_ctx(&self) -> EvalCtx {
        self.ctx(OperandMode::Cached, self.theme_steps.min(MAX_THEME_STEPS_PER_SHAPE))
    }

    /// The context of the cells with no saved value, with the steps of the first shape. `Live`: a cell that such a formula reads is worked out as well (it may have no saved value either).
    pub(super) fn unsaved_ctx(&self) -> EvalCtx {
        self.ctx(OperandMode::Live, self.unsaved_steps.min(MAX_UNSAVED_STEPS_PER_SHAPE))
    }

    /// Whether what `ctx` holds takes more than half of its memory.
    pub(super) fn is_half_full(&self, ctx: &EvalCtx) -> bool {
        ctx.bytes_held() > self.bytes / 2
    }

    fn ctx(&self, operands: OperandMode, steps: u64) -> EvalCtx {
        EvalCtx::new(EvalOptions { operands, ..EvalOptions::default() }, Budget { steps, bytes: self.bytes })
    }
}
