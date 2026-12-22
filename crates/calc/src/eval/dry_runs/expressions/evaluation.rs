//! A validation evaluation of one document: expressions worked out on its sheets, one after the other, sharing what the evaluator builds.

use diacraft_doc::{Document, SheetRef};

use crate::eval::values::value::{CellError, Value};
use crate::eval::{Budget, Env, EvalCtx, EvalOptions, Evaluator, OperandMode, SetfMode};

use super::Expression;

/// A validation evaluation of one document: expressions worked out on its sheets, one after the other, sharing what the evaluator builds.
pub struct Evaluation<'d> {
    ev: Evaluator<'d, 'static>,
}

impl<'d> Evaluation<'d> {
    /// An evaluation of `doc` within `budget`. Other cells are worked out as a recalculation would (`OperandMode::Live`), and a `SETF` writes nothing.
    #[must_use]
    pub fn new(doc: &'d Document, budget: Budget) -> Evaluation<'d> {
        let options = EvalOptions { operands: OperandMode::Live, setf: SetfMode::Inert, validation: true, ..EvalOptions::default() };
        Evaluation { ev: Evaluator::owning(doc, EvalCtx::new(options, budget)) }
    }

    /// Works `expression` out on `sheet` (the sheet its references and calls are read on). A text that does not parse is the bad-argument error, and a run the budget stopped is
    /// the loop error ([`Evaluation::exhausted`] says which).
    pub fn evaluate(&mut self, sheet: &SheetRef, expression: &Expression) -> Value {
        let Ok(expr) = &expression.formula.ast else { return Value::Error(CellError::Value) };
        let env = Env::new(sheet.clone(), None);
        self.ev.eval(expr, &env)
    }

    /// Whether the budget has run out, of steps or of memory: everything worked out after that is an error and not a result.
    #[must_use]
    pub fn exhausted(&self) -> bool {
        self.ev.exhausted()
    }

    /// The steps the budget has left.
    #[must_use]
    pub fn steps_left(&self) -> u64 {
        self.ev.steps_left()
    }
}
