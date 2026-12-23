//! `SETF`: the call that writes a formula into another cell.
//!
//! A `SETF` writes when its cell is worked out ([`SetfMode::Perform`]), as `docs/commands/sheet.md`, "SETF in a recalculation", says, and its value is 0.
//! The cell its `GETREF` names is located and written, never read. The write rides with the
//! result of the cell the call is worked out in (`CellEval::setf`), and [`ask`] queues it only when that cell is worked out *as itself*
//! ([`Evaluator::evaluate_cell`]): a formula that reads the cell's value asks for nothing, so a cell worked out for some other input does not write over a
//! person's value at its target. The commit makes the writes once its cells are all worked out ([`settle`], [`WriteOrigin::Setf`]), within
//! [`MAX_SETF_WRITES`], [`MAX_SETF_ROUNDS`] and [`MAX_SETF_QUEUED`]. The evaluator never changes the document: the oracle ([`crate::recalc_all`]) and the
//! work of the document before an edit take [`SetfMode::Inert`], the dry run ([`crate::evaluate_text`]) drops the queue, and an action cell runs only through
//! `action.rs`.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellClass, CellEdit, Document, FormulaSlot, Lookup, Resolver, SheetKind, SheetRef, WriteOrigin, cell_info};
use diacraft_formula::{Call, Expr, Formula, Number};
use diacraft_units::{Unit, parse_unit};

use crate::eval::reading::cells::CellEval;
use crate::eval::values::strnum::format_number;
use crate::eval::values::value::{CellError, Value};
use crate::eval::{Budget, CellAddress, EvalCtx, Evaluator, SetfMode, Site};
use crate::propagate::commit::CommitReport;
use crate::propagate::commit_memory::CommitMemory;
use crate::rules::{BAD_ARGUMENT_ERROR, LOOP_ERROR, MAX_SETF_QUEUED, MAX_SETF_ROUNDS, MAX_SETF_WRITES};

/// One write a `SETF` call asks for: the cell, and the formula to give it.
#[derive(Clone, Debug)]
pub(crate) struct SetfEffect {
    pub target: CellAddress,
    pub formula: Arc<Formula>,
}

/// What the working-out of one formula reached of the calls that act, in the order it reached them.
#[derive(Debug, Default)]
pub(crate) struct OpenCalls {
    /// The writes its `SETF` calls ask for.
    pub effects: Vec<SetfEffect>,
    /// The commands its `DOCMD` calls ask for, in an action cell whose item was chosen and in no other (`action.rs`).
    pub commands: Option<Vec<u32>>,
    /// Its `SETF` calls that came to an error, and so ask for no write.
    pub failed: u64,
    /// The calls past [`MAX_SETF_QUEUED`], which were not kept.
    pub over: u64,
}

/// What a commit's rerun of the cells a round changed gives back: its report, and the effects it queued.
pub(crate) type Rerun<'a> = dyn FnMut(&mut Document, &Budget, &mut CommitMemory, Vec<(SheetRef, CellAddr)>) -> (CommitReport, Vec<SetfEffect>) + 'a;

/// `SETF(target, value)`: 0, and the write queued under [`SetfMode::Perform`]. See the module documentation.
pub(crate) fn setf(ev: &mut Evaluator<'_, '_>, site: &Site<'_>) -> Value {
    let value = call(ev, site);
    if value.is_failure() {
        ev.ctx.calls.failed = ev.ctx.calls.failed.saturating_add(1);
    }
    value
}

/// Counts a call of `SETF` that was refused for the number of its arguments, before it was worked out, among the calls that failed.
pub(crate) fn note_bad_call(calls: &mut OpenCalls, c: &Call) {
    if c.is("SETF") {
        calls.failed = calls.failed.saturating_add(1);
    }
}

/// The call itself: its value, and the write it asks for queued.
fn call(ev: &mut Evaluator<'_, '_>, site: &Site<'_>) -> Value {
    let perform = ev.ctx.opts.setf == SetfMode::Perform;
    let mut text: Option<Arc<str>> = None;
    if let Some(value) = site.arg(1) {
        match ev.eval(value, site.env) {
            Value::Text(t) if !ev.work(t.len()) => return Value::Error(LOOP_ERROR),
            Value::Text(t) if !t.trim().is_empty() && !diacraft_formula::parse(&t).is_parsed() => return Value::Error(CellError::Value),
            e @ (Value::Error(_) | Value::Unsupported(_)) => return e,
            other if perform => match formula_text(ev, &other) {
                Ok(t) => text = Some(t),
                Err(e) => return e,
            },
            _ => {}
        }
    }
    if !perform {
        return Value::num(0.0);
    }
    let target = match target_of(ev, site) {
        Ok(t) => t,
        Err(e) => return e,
    };
    // A blank text writes nothing: it is no formula (the call is 0 all the same, as it was).
    let Some(text) = text.filter(|t| !t.trim().is_empty()) else { return Value::num(0.0) };
    // The text is parsed again for the write, and charged by its length as the first parse was: it parsed above, so this is a formula.
    if !ev.work(text.len()) {
        return Value::Error(LOOP_ERROR);
    }
    let formula = Arc::new(diacraft_formula::parse(&text));
    if !formula.is_parsed() {
        return Value::Error(CellError::Value);
    }
    queue(ev, SetfEffect { target, formula });
    Value::num(0.0)
}

/// The text a value gives as the formula a `SETF` writes: a string as it is, a number as a formula that reads back as that number (a bare number where it has no
/// unit or the drawing's own, which a cell reads in the unit it shows; otherwise the number in its unit), and any other value as
/// `vString` makes it (`TRUE`, `RGB(r, g, b)`, a currency's own form).
fn formula_text(ev: &mut Evaluator<'_, '_>, value: &Value) -> Result<Arc<str>, Value> {
    if let Value::Number(q) = value
        && q.unit != Unit::Date
        && !q.is_multidimensional()
    {
        if (q.unit == Unit::Unitless && q.dim() == 0) || q.unit == Unit::DrawingDefault {
            return Ok(Arc::from(format_number(q.stored)));
        }
        let shown = q.value_in(q.unit).unwrap_or(q.stored);
        return Ok(Arc::from(diacraft_formula::print(&Expr::Number(Number::with_unit(shown, q.unit)))));
    }
    ev.read_text(value)
}

/// The arguments of `first` when it is a `GETREF` with no qualifier, the form in which a `SETF` names its target by a reference: the cell of the one reference it
/// holds is **located and never read** ("`SETF`'s target is not read"). The walk of a formula's references asks the same question
/// (`facts.rs`), so that the cell the call writes and the cell that is no read of the formula are one and the same.
pub(crate) fn through_getref(first: &Expr) -> Option<&[Option<Expr>]> {
    match first {
        Expr::Call(c) if c.is("GETREF") && c.qualifiers.is_empty() => Some(&c.args),
        _ => None,
    }
}

/// The cell the first argument names, found as a reference in a formula is: `GETREF(cell)`, or a string that reads as one reference. Any other first
/// argument is `#VALUE!`, a reference that names no cell or a cell that is nowhere is `#REF!`.
fn target_of(ev: &mut Evaluator<'_, '_>, site: &Site<'_>) -> Result<CellAddress, Value> {
    let bad = || Value::Error(BAD_ARGUMENT_ERROR);
    let Some(first) = site.arg(0) else { return Err(bad()) };
    let (sheet, addr) = if let Some(args) = through_getref(first) {
        let [Some(Expr::Ref(r))] = args else { return Err(bad()) };
        ev.locate(r, site.env)?
    } else {
        let named = ev.eval(first, site.env);
        let Value::Text(name) = named else { return Err(if named.is_failure() { named } else { bad() }) };
        if !ev.work(name.len()) {
            return Err(Value::Error(LOOP_ERROR));
        }
        let parsed = diacraft_formula::parse(&name);
        match &parsed.ast {
            Ok(Expr::Ref(r)) => ev.locate(r, site.env)?,
            _ => return Err(bad()),
        }
    };
    // A row or a section that is not there is not made by a write. A cell that the sheet can hold there and does not (`LockWidth` at its default, the `Checked` of a row of
    // `Actions` that gives none) is the sheet's own, with its default, and may be written.
    let exists = ev
        .res
        .resolve(&sheet, &addr)
        .is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some() || (found.listed && sheet_can_hold(&ev.res, &sheet, &addr)));
    if !exists {
        return Err(Value::Error(CellError::Ref));
    }
    Ok(CellAddress::new(sheet, addr))
}

/// Whether a cell the catalogue lists has a place at `addr` on `sheet`: a cell of the page-sheet class on a page or a master's page sheet, a style's own cell on a style and the other
/// direct cells on any sheet, a cell of a section that is there, and a cell of a row that is there.
pub fn sheet_can_hold(res: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr) -> bool {
    match (&addr.section, &addr.row) {
        (None, _) => match cell_info(None, addr.cell.as_str()).class {
            CellClass::PageSheet => SheetKind::of(sheet) == SheetKind::Page,
            CellClass::StyleFlag(_) | CellClass::StyleLocal => SheetKind::of(sheet) == SheetKind::Style,
            _ => true,
        },
        (Some(section), None) => res.section_layers(sheet, section).is_some_and(|layers| !layers.is_empty()),
        (Some(section), Some(row)) => {
            res.row_cell_names(sheet, section, row).is_some_and(|names| !names.is_empty())
                || res.effective_row_keys(sheet, section).is_some_and(|rows| rows.iter().any(|r| &r.key == row))
        }
    }
}

/// Keeps an effect with the cell being worked out (`EvalCtx::calls`), charged to the memory of the working-out; one past [`MAX_SETF_QUEUED`] in that cell is not
/// kept and is counted, to be dropped when the cell asks ([`ask`]). The cell's result carries it, and it is queued only if the cell is worked out as itself.
fn queue(ev: &mut Evaluator<'_, '_>, effect: SetfEffect) {
    if ev.ctx.calls.effects.len() >= MAX_SETF_QUEUED {
        ev.ctx.calls.over = ev.ctx.calls.over.saturating_add(1);
        return;
    }
    let bytes = (effect.formula.source.len() as u64).saturating_add(crate::rules::KEY_BYTES);
    if ev.ctx.hold_bytes(bytes) {
        ev.ctx.calls.effects.push(effect);
    }
}

/// The calls of the cell about to be worked out begin empty: the list of the cell being worked out now (an outer one, when this cell is read in the middle of its
/// formula) is set aside, and handed back to [`close_calls`].
pub(crate) fn open_calls(ctx: &mut EvalCtx) -> OpenCalls {
    std::mem::take(&mut ctx.calls)
}

/// The cell's working-out is over: its calls (and how many were past the most one cell keeps) are what it reached, and the outer cell's list is put back.
pub(crate) fn close_calls(ctx: &mut EvalCtx, outer: OpenCalls) -> OpenCalls {
    std::mem::replace(&mut ctx.calls, outer)
}

/// **The cell at `at` was worked out as itself, giving `out`: its calls ask for their writes**, in the order they were reached, past [`MAX_SETF_QUEUED`] queued in one
/// pass dropped and counted. A cell asks once in a pass, so a cell asked for twice (a master's cell a pass works out and then writes) queues its calls once. A cell read as
/// an operand never gets here (`Evaluator::read_cell`), which is the point: only the cell that holds a call, worked out for its own reasons, asks for its write.
pub(crate) fn ask(ev: &mut Evaluator<'_, '_>, at: &CellAddress, out: &CellEval) {
    if out.setf.is_empty() && out.setf_over == 0 {
        return;
    }
    let key = (at.sheet.clone(), at.addr.clone());
    if ev.ctx.setf_asked.contains(&key) || !ev.ctx.hold_bytes(crate::rules::KEY_BYTES) {
        return;
    }
    ev.ctx.setf_asked.insert(key);
    let mut dropped = out.setf_over;
    for effect in &out.setf {
        if ev.ctx.setf.len() >= MAX_SETF_QUEUED || !ev.ctx.hold_bytes(crate::rules::KEY_BYTES) {
            dropped = dropped.saturating_add(1);
            continue;
        }
        ev.ctx.setf.push(effect.clone());
    }
    ev.ctx.setf_dropped = ev.ctx.setf_dropped.saturating_add(dropped);
}

/// Whether the cell already holds what the effect writes: this formula text of its own, or, with no formula, the number the text is.
fn holds(doc: &Document, effect: &SetfEffect) -> bool {
    let Some(sheet) = doc.sheet_of(&effect.target.sheet) else { return false };
    match sheet.lookup(&effect.target.addr) {
        Lookup::Found(cell) => match &cell.formula {
            FormulaSlot::Local(f) => f.source == effect.formula.source,
            FormulaSlot::Absent => is_the_number_of(&effect.formula, cell),
            FormulaSlot::Inherit | FormulaSlot::NoFormula => false,
        },
        Lookup::Missing | Lookup::Deleted => false,
    }
}

/// Whether `formula` is a number alone, and the one `cell` holds as its value, in the same unit or in none written.
fn is_the_number_of(formula: &Formula, cell: &Cell) -> bool {
    let (Ok(Expr::Number(literal)), Some(value), None) = (&formula.ast, &cell.value, &cell.error) else { return false };
    let Some(written) = literal.quantity() else { return false };
    let unit = cell.unit.as_deref();
    let same_unit = match written.unit {
        Unit::Unitless => unit.is_none_or(|held| !held.trim().eq_ignore_ascii_case("STR")),
        other => unit.and_then(parse_unit) == Some(other),
    };
    same_unit && value.number() == Some(written.stored)
}

/// Makes the writes of `effects` and counts them in `report`. Of the calls that name one cell the last wins, as the writes are made in the order the calls were
/// reached and the last one stays, so a cell is written once and the calls before it are counted as `setf_same`, as is a call whose target holds its text
/// already: **a round that leaves the cells as it found them has written nothing**, which is how a pair of calls that write one cell two texts, each time they
/// are worked out, comes to rest. A write past `left` is dropped, and one the model refuses (a row marked deleted, a limit) is refused. → the cells that were
/// written, which what reads them is worked out again from.
pub(crate) fn perform(doc: &mut Document, effects: Vec<SetfEffect>, left: &mut usize, report: &mut CommitReport) -> Vec<(SheetRef, CellAddr)> {
    let mut last: HashMap<&CellAddress, usize> = HashMap::with_capacity(effects.len());
    for (at, effect) in effects.iter().enumerate() {
        last.insert(&effect.target, at);
    }
    let keep: Vec<bool> = effects.iter().enumerate().map(|(at, effect)| last.get(&effect.target) == Some(&at)).collect();
    drop(last);
    let mut written = Vec::new();
    for (effect, keep) in effects.into_iter().zip(keep) {
        if !keep || holds(doc, &effect) {
            report.setf_same = report.setf_same.saturating_add(1);
            continue;
        }
        if *left == 0 {
            report.setf_dropped = report.setf_dropped.saturating_add(1);
            continue;
        }
        let SetfEffect { target, formula } = effect;
        match doc.write_cell(&target.sheet, &target.addr, CellEdit::Formula { formula, value: None }, WriteOrigin::Setf) {
            Ok(_) => {
                *left -= 1;
                report.setf_written = report.setf_written.saturating_add(1);
                written.push((target.sheet, target.addr));
            }
            Err(_) => report.setf_refused = report.setf_refused.saturating_add(1),
        }
    }
    written
}

/// Makes the `SETF` writes a commit's working-out queued, works out again what they changed with `rerun`, and goes on while that queues more, within the loop
/// budget ([`MAX_SETF_WRITES`] writes, [`MAX_SETF_ROUNDS`] rounds), the work budget (`budget`, less what the commit has taken) and the memory the commit has left
/// (`memory`). Everything the rounds do is added to `report`.
pub(crate) fn settle(
    doc: &mut Document,
    budget: &Budget,
    mut effects: Vec<SetfEffect>,
    report: &mut CommitReport,
    memory: &mut CommitMemory,
    rerun: &mut Rerun<'_>,
) {
    let mut writes_left = MAX_SETF_WRITES;
    let mut rounds = 0_usize;
    while !effects.is_empty() {
        // A run cut short is no result to act on, and a loop that keeps going is stopped: the rest is dropped, and counted.
        if report.budget_exhausted || rounds >= MAX_SETF_ROUNDS {
            report.setf_dropped = report.setf_dropped.saturating_add(effects.len() as u64);
            return;
        }
        rounds += 1;
        report.setf_rounds = report.setf_rounds.saturating_add(1);
        let changed = perform(doc, std::mem::take(&mut effects), &mut writes_left, report);
        if changed.is_empty() {
            return;
        }
        let left = Budget { steps: budget.steps.saturating_sub(report.stats.steps), bytes: memory.left() };
        if left.steps == 0 {
            report.budget_exhausted = true;
            return;
        }
        let (mut next, more) = rerun(doc, &left, memory, changed);
        if writes_left == 0 {
            // Every write is made: what the cells worked out again reach is the calls already dropped, and is not counted a second time.
            next.setf_dropped = 0;
            report.absorb(&next);
            return;
        }
        report.absorb(&next);
        effects = more;
    }
}
