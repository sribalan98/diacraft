//! The run of an action cell when its item is chosen: what its formula asks for, and the writes it asked for made.
//!
//! * [`action_calls`] works the formula out once, on the sheet that holds the row, as a cell's own formula is worked out, and changes nothing. It gives the calls the working-out
//!   reached: each `SETF` with the text its value had at that moment, and each `DOCMD` with its number.
//! * [`ActionCalls::write`] makes the writes when the working-out has ended.
//! * **The order is a project rule**, and these two are its only place: all writes first, in the order their calls were reached and the last one to a
//!   cell winning, then the commands in the order theirs were reached. To flip to a write made at its call, change them and nothing else.
//! * No recalculation comes here: `cells.rs` gives an action cell its saved value.

use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, SheetRef};
use diacraft_formula::Call;

use crate::eval::calls::setf::{OpenCalls, SetfEffect};
use crate::eval::values::value::Value;
use crate::eval::{Budget, CellAddress, Env, EvalCtx, EvalOptions, Evaluator, OperandMode, SetfMode};
use crate::propagate::commit::CommitReport;
use crate::rules::{BAD_ARGUMENT_ERROR, MAX_SETF_QUEUED, MAX_SETF_WRITES};

/// What the formula of an action cell asked for, worked out and not yet done.
#[derive(Debug, Default)]
pub struct ActionCalls {
    effects: Vec<SetfEffect>,
    commands: Vec<u32>,
    failed: u64,
    dropped: u64,
    in_error: bool,
    exhausted: bool,
}

/// What [`ActionCalls::write`] did.
#[derive(Debug, Default)]
pub struct ActionWrites {
    /// The cells that were given another formula, in the order they were written.
    pub written: Vec<CellAddress>,
    /// The calls not made: those past [`MAX_SETF_WRITES`] writes, and those past [`MAX_SETF_QUEUED`] calls.
    pub dropped: u64,
    /// The writes the document refused (a row marked deleted, a limit of a sheet).
    pub refused: u64,
}

impl ActionCalls {
    /// The cells the writes are for, in the order their calls were reached: a cell named twice is here twice.
    pub fn targets(&self) -> impl Iterator<Item = &CellAddress> {
        self.effects.iter().map(|effect| &effect.target)
    }

    /// Takes out the writes to the cells `unwanted` names. → how many calls that was.
    pub fn leave_out(&mut self, mut unwanted: impl FnMut(&CellAddress) -> bool) -> u64 {
        let before = self.effects.len();
        self.effects.retain(|effect| !unwanted(&effect.target));
        u64::try_from(before.saturating_sub(self.effects.len())).unwrap_or(u64::MAX)
    }

    /// The numbers of the commands asked for, in the order their calls were reached. Nothing here runs one.
    pub fn commands(&self) -> &[u32] {
        &self.commands
    }

    /// The `SETF` calls that came to an error: each changes no cell.
    pub fn failed(&self) -> u64 {
        self.failed
    }

    /// Whether the formula as a whole came to an error.
    pub fn in_error(&self) -> bool {
        self.in_error
    }

    /// Whether the budget ran out: what was asked for is then no result to act on.
    pub fn exhausted(&self) -> bool {
        self.exhausted
    }

    /// Makes the writes on `doc`, at most [`MAX_SETF_WRITES`] of them. The cells that read the written ones are the caller's to work out, as after any edit.
    pub fn write(self, doc: &mut Document) -> ActionWrites {
        let mut report = CommitReport::default();
        let mut left = MAX_SETF_WRITES;
        let written = crate::eval::calls::setf::perform(doc, self.effects, &mut left, &mut report);
        ActionWrites {
            written: written.into_iter().map(|(sheet, addr)| CellAddress::new(sheet, addr)).collect(),
            dropped: self.dropped.saturating_add(report.setf_dropped),
            refused: report.setf_refused,
        }
    }
}

/// Works out the formula of the action cell `at`, which its sheet or its master holds, and gives the calls it reached. `None` for a cell with no formula that parses.
pub fn action_calls(doc: &Document, at: &CellAddress, options: &EvalOptions, budget: &Budget) -> Option<ActionCalls> {
    let options = EvalOptions { operands: OperandMode::Live, setf: SetfMode::Perform, validation: false, ..options.clone() };
    let mut ctx = EvalCtx::new(options, *budget);
    let in_error = {
        let mut ev = Evaluator::new(doc, &mut ctx);
        let found = ev.res.resolve(&at.sheet, &at.addr)?;
        let FormulaSlot::Local(formula) = &found.formula.cell?.formula else { return None };
        let formula = Arc::clone(formula);
        let Ok(expr) = &formula.ast else { return None };
        let on: SheetRef = found.on.clone();
        let mut env = Env::new(on, found.rebind.clone());
        env.cell = Some(at.addr.clone());
        ev.work_named(&formula, &env);
        ev.ctx.calls = OpenCalls { commands: Some(Vec::new()), ..OpenCalls::default() };
        ev.eval(expr, &env).is_failure()
    };
    let OpenCalls { effects, commands, failed, over } = std::mem::take(&mut ctx.calls);
    Some(ActionCalls { effects, commands: commands.unwrap_or_default(), failed, dropped: over, in_error, exhausted: ctx.stats.budget_exhausted })
}

/// `DOCMD(id)` in an action cell whose item was chosen: 0, and the number kept when it is a whole one. `None` for any other call, and in any other cell.
// Limits the command to a whole u32.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the command is a whole from 0 to u32::MAX")]
pub(crate) fn command(ev: &mut Evaluator<'_, '_>, c: &Call, env: &Env) -> Option<Value> {
    if ev.ctx.calls.commands.is_none() || !c.qualifiers.is_empty() || !c.is("DOCMD") {
        return None;
    }
    let [Some(id)] = c.args.as_slice() else { return Some(Value::Error(BAD_ARGUMENT_ERROR)) };
    let value = ev.eval(id, env);
    if value.is_failure() {
        return Some(value);
    }
    let number = match ev.read_double_arith(&value, env) {
        Ok(quantity) => quantity.stored,
        Err(error) => return Some(error),
    };
    if number.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&number) {
        return Some(Value::num(0.0));
    }
    let calls = &mut ev.ctx.calls;
    let queued = calls.effects.len();
    if let Some(commands) = calls.commands.as_mut() {
        if commands.len().saturating_add(queued) < MAX_SETF_QUEUED {
            commands.push(number as u32);
        } else {
            calls.over = calls.over.saturating_add(1);
        }
    }
    Some(Value::num(0.0))
}
