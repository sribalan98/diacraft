//! The evaluator of this crate: [`Evaluator::evaluate_cell`].

use std::sync::Arc;

use crate::eval::reading::cells::CellEval;
use crate::eval::{CellAddress, Evaluator};

use super::Calculator;

/// The evaluator of this crate: [`Evaluator::evaluate_cell`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Native;

impl Calculator for Native {
    fn calculate(&mut self, ev: &mut Evaluator<'_, '_>, at: &CellAddress) -> Arc<CellEval> {
        ev.evaluate_cell(at)
    }
}
