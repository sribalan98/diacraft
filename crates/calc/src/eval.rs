//! The evaluator: a formula's tree reduced to one value, against the document model.
//!
//! **Where it runs.** A formula runs on the *inheritor*: the sheet it was asked on, whichever sheet holds the text (a master shape, a
//! style), so `Width` in an inherited `LocPinX` is the instance's own. [`Evaluator`] holds the document, a resolver of it and an [`EvalCtx`], and
//! `Evaluator::evaluate` takes the cell it is to work out. [`OperandMode::Cached`] reads a referenced cell as the file saved it, so that each cell is tested
//! alone; [`OperandMode::Live`] works it out first, memoised, as a recalculation after an edit does. Both read a failing cell at its last good value.
//!
//! **Hostile input.** Every node and every cell read costs a step of the [`Budget`], and a spent budget, a cycle and a chain deeper than [`MAX_NATIVE_DEPTH`]
//! give [`LOOP_ERROR`], counted in [`EvalStats`]. Native recursion follows the nesting of one formula (at most `diacraft_formula::MAX_NESTING`), a chain
//! `a+b+c+...` is walked in a loop, and a chain of cells in Live mode with an explicit stack (`cells::prewarm`).

pub(crate) mod calls;
mod context;
pub(crate) mod dry_runs;
pub(crate) mod reading;
pub(crate) mod references;
pub(crate) mod values;

pub use context::budget::Budget;
pub use context::eval_ctx::EvalCtx;
pub use context::eval_options::{Clock, EvalOptions, FileInfo, OperandMode, SetfMode};
pub use context::eval_stats::EvalStats;
pub use reading::cell_address::CellAddress;

pub(crate) use calls::site::Site;
pub(crate) use context::ctx_slot::CtxSlot;
pub(crate) use context::env::Env;
use context::scratch_hold::ScratchHold;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_formula::{BinaryOp, Call, Expr, Number, UnaryOp, currency_by_code};
use diacraft_units::{Quantity, Unit};

use crate::eval::calls::registry::{self, Kind};
use crate::eval::references::row_names::RowNames;
use crate::eval::references::shapes::{PeerLevel, ShapeIndex};
use crate::eval::values::ops;
use crate::eval::values::strnum::multidimensional;
use crate::eval::values::value::{CellError, Rgb, Value};
use crate::functions::field_text::colour_as_number;
use crate::rules::{BAD_ARGUMENT_ERROR, LOOP_ERROR, MAX_NATIVE_DEPTH, UNITS_PER_STEP};

thread_local! {
    static SCRATCH: RefCell<Option<Arc<dyn ScratchAllowance>>> = const { RefCell::new(None) };
}

/// A caller's allowance shared by simultaneously live evaluators. Each evaluator still has its own ordinary byte and step limits.
pub trait ScratchAllowance: std::fmt::Debug + Send + Sync {
    /// Takes the bytes if they fit. A refusal leaves the bytes available to other readers.
    fn try_hold(&self, bytes: u64) -> bool;
    /// Gives back a previously admitted charge.
    fn release(&self, bytes: u64);
}

/// The evaluator over a document.
pub struct Evaluator<'d, 'c> {
    pub(crate) doc: &'d Document,
    pub(crate) res: Resolver<'d>,
    pub(crate) ctx: CtxSlot<'c>,
    pub(crate) owners: HashMap<Owner, ShapeIndex>,
    pub(crate) peers: HashMap<(Owner, Vec<u32>), PeerLevel>,
    /// What an instance's master is called in a formula (`shapes::master_stem`), by the master's `ID`, for the masters found.
    pub(crate) stems: HashMap<u32, Option<Arc<str>>>,
    /// The document's pages, masters, styles and faces by name, each listed on first use (`names.rs`).
    pub(crate) names: crate::eval::references::names::DocNames,
    /// The ties of each shape's `Relationships` cell, read once: `None` for a shape with no such cell.
    pub(crate) ties: HashMap<SheetRef, Option<Arc<crate::functions::cells::Ties>>>,
    /// What each page's `Connect` records say, by shape, found when a validation function first asks (`functions/validation.rs`).
    pub(crate) glue: HashMap<u32, Arc<crate::functions::validation::GlueIndex>>,
    /// The names of the rows of a section as a sheet sees them, listed when a reference to a row finds nothing under its exact spelling
    /// (`row_names.rs`).
    pub(crate) row_names: HashMap<(SheetRef, SectionKey), Rc<RowNames>>,
    /// The keys of the rows of a section as a sheet sees them, in order, listed when a reference to a row by its number first needs them (`row_numbers.rs`).
    pub(crate) row_order: HashMap<(SheetRef, SectionKey), Rc<Vec<RowKey>>>,
    /// The group whose scheme cells a shape reads in place of the page's, for a shape in a group (`functions/color.rs`).
    pub(crate) scheme_groups: HashMap<SheetRef, Option<SheetRef>>,
    /// The drawing's language (`diacraft_doc::lang::reading_language`), which a run with no `LangID` anywhere is in: read the first time a measure needs it
    /// (`functions/measure.rs`), as the renderer reads it once a frame.
    pub(crate) document_language: std::cell::OnceCell<diacraft_doc::lang::Tag>,
    /// The styles that can give a sheet a formula the listing of the sheets that name a page or the graph of a page looks at, found when first asked (`pages.rs`).
    pub(crate) style_reach: Option<Rc<crate::propagate::pages::StyleReach>>,
    /// The theme's answers, by the look of the sheet that asked (`theme/look_answers.rs`).
    pub(crate) looks: crate::theme::look_answers::LookAnswers,
    depth: usize,
}

impl<'d> Evaluator<'d, 'static> {
    /// An evaluator of `doc` that **holds its context itself**, for a caller that keeps the evaluator beside the document it reads and cannot borrow a context from
    /// anywhere: what it builds as it works (the lists of shapes, the names, the memo of the cells worked out) lives as long as it does, so a reader that
    /// works many cells out over its life builds them once. [`Evaluator::new`] lends a context and is for a caller that has one.
    pub fn owning(doc: &'d Document, ctx: EvalCtx) -> Evaluator<'d, 'static> {
        Evaluator::with_slot(doc, CtxSlot::Own(Box::new(ctx)))
    }

    /// [`Evaluator::owning`] over a resolver the caller made, for a document whose styles and pages the caller has already put in maps by `ID`
    /// ([`Resolver::sharing`]): the evaluator reads those lists no more.
    pub fn owning_over(res: Resolver<'d>, ctx: EvalCtx) -> Evaluator<'d, 'static> {
        let mut evaluator = Evaluator::owning(res.document(), ctx);
        evaluator.res = res;
        evaluator
    }
}

impl<'d, 'c> Evaluator<'d, 'c> {
    /// An evaluator of `doc`. It builds nothing until a read needs it, and keeps what it builds, so one evaluator should work out as
    /// many cells as the caller has.
    pub fn new(doc: &'d Document, ctx: &'c mut EvalCtx) -> Evaluator<'d, 'c> {
        Evaluator::with_slot(doc, CtxSlot::Lent(ctx))
    }

    fn with_slot(doc: &'d Document, ctx: CtxSlot<'c>) -> Evaluator<'d, 'c> {
        Evaluator {
            doc,
            res: Resolver::new(doc),
            ctx,
            owners: HashMap::new(),
            peers: HashMap::new(),
            stems: HashMap::new(),
            names: Default::default(),
            ties: HashMap::new(),
            glue: HashMap::new(),
            row_names: HashMap::new(),
            row_order: HashMap::new(),
            scheme_groups: HashMap::new(),
            document_language: std::cell::OnceCell::new(),
            style_reach: None,
            looks: Default::default(),
            depth: 0,
        }
    }

    /// The steps left of the budget of the context the evaluator works in.
    pub fn steps_left(&self) -> u64 {
        self.ctx.steps_left()
    }

    /// Gives the context the evaluator works in `steps` more to spend, for a caller that takes them from a budget of its own a few at a time. A budget
    /// that has run out stays out: [`EvalStats::budget_exhausted`] is for good, and everything after it gives [`LOOP_ERROR`].
    pub fn grant_steps(&mut self, steps: u64) {
        self.ctx.grant_steps(steps);
    }

    /// The options of the evaluation.
    pub fn options(&self) -> &EvalOptions {
        &self.ctx.opts
    }

    /// The statistics so far.
    pub fn stats(&self) -> EvalStats {
        self.ctx.stats
    }

    /// Whether the sheet holds an end cell (`BeginX`, `BeginY`, `EndX` or `EndY`): what `IS1D` reads (a connector or a line).
    pub(crate) fn has_ends(&mut self, sheet: &SheetRef) -> bool {
        ["BeginX", "BeginY", "EndX", "EndY"]
            .iter()
            .any(|cell| self.res.resolve(sheet, &CellAddr::direct(cell)).is_some_and(|r| r.formula.cell.is_some() || r.value.cell.is_some()))
    }

    /// Runs `work` with the file's first theme part selected where a sheet reads no theme (the narrowing: the oracle's
    /// second reading of a colour under a scheme the file no longer selects). A scheme cell that gives 0 because the sheet holds none, or follows a page
    /// that holds none, reads as [`crate::rules::FIRST_THEME_PART`], which `THEMEVAL` takes as the first part; a cell the sheet holds as an explicit 0
    /// stays 0.
    ///
    /// **The two readings have a memo each, for the whole walk.** In the live mode the cells a cell reads are worked out first and remembered, and under
    /// the second reading they are worked out under it: [`EvalCtx::theme_memo`] is swapped in for the memo of the first reading while `work` runs, and is
    /// the same map from one cell to the next, so a chain of cells is worked out once under each reading. (A memo made afresh for each cell worked its
    /// whole chain out again for each: a chain of 400 cost 738,600 steps against 10,400 for the first reading alone.) The cells it holds are held
    /// memory, accounted as the first memo's are, and go with [`EvalCtx::invalidate`]. In the cached mode no cell is memoised and the swap changes nothing.
    ///
    /// **What the reading leaves as it was.** The first reading's memo and cells in progress. The theme fallbacks the reading took (a scheme number no
    /// part holds takes the first part: that is this reading's way of selecting it) are not counted. The flags a cell sets for the cell that reads it (the
    /// clock, a stand-in face, a formula that can only fail, a no-shadow branch) need no care: `compute_cell` takes them at the start of every cell and puts
    /// them back at the end, and nothing reads them between two cells. **The steps it spends are spent**: it is work of the walk, and a budget it ends is
    /// the run's.
    pub(crate) fn under_first_theme_part<R>(&mut self, work: impl FnOnce(&mut Self) -> R) -> R {
        let theme_memo = std::mem::take(&mut self.ctx.theme_memo);
        let first_memo = std::mem::replace(&mut self.ctx.memo, theme_memo);
        let in_progress = std::mem::take(&mut self.ctx.in_progress);
        let fallbacks = self.ctx.stats.theme_fallbacks;
        self.ctx.first_theme_part = true;
        let out = work(self);
        self.ctx.first_theme_part = false;
        self.ctx.theme_memo = std::mem::replace(&mut self.ctx.memo, first_memo);
        self.ctx.in_progress = in_progress;
        self.ctx.stats.theme_fallbacks = fallbacks;
        out
    }

    /// Costs `n` steps; false when the budget is spent.
    pub(crate) fn steps(&mut self, n: usize) -> bool {
        self.ctx.take_steps(n as u64)
    }

    /// Costs the work of `units` bytes or nodes at [`UNITS_PER_STEP`] to a step (and one for the call), before it is done.
    pub(crate) fn work(&mut self, units: usize) -> bool {
        self.ctx.take_steps((units / UNITS_PER_STEP) as u64 + 1)
    }

    fn enter(&mut self) -> bool {
        self.enter_n(1)
    }

    fn leave(&mut self) {
        self.leave_n(1);
    }

    /// Enters `n` levels of native depth at once: a cell read in place stacks the frames of the whole read (resolve, work out, evaluate),
    /// which weigh many times a node's, so it counts as [`CELL_HOP_DEPTH`](crate::rules::CELL_HOP_DEPTH) levels (a chain of 170 cells read from inside a function
    /// overflowed 512 KiB when each counted as one).
    pub(crate) fn enter_n(&mut self, n: usize) -> bool {
        if self.depth.saturating_add(n) > MAX_NATIVE_DEPTH {
            self.ctx.stats.depth_limit_hits += 1;
            self.ctx.depth_seen += 1;
            return false;
        }
        self.depth += n;
        true
    }

    pub(crate) fn leave_n(&mut self, n: usize) {
        self.depth = self.depth.saturating_sub(n);
    }

    /// Works out one expression in a context.
    pub(crate) fn eval(&mut self, e: &Expr, env: &Env) -> Value {
        if !self.ctx.take_step() {
            return Value::Error(LOOP_ERROR);
        }
        if !self.enter() {
            return Value::Error(LOOP_ERROR);
        }
        let v = self.eval_node(e, env);
        self.leave();
        v
    }

    fn eval_node(&mut self, e: &Expr, env: &Env) -> Value {
        match e {
            Expr::Number(n) => literal_number(n),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Str(s) => Value::Text(Arc::clone(s)),
            Expr::Color { r, g, b } => Value::Color(Rgb { r: *r, g: *g, b: *b }),
            Expr::Currency { value, code } => match currency_by_code(code) {
                Some(c) => Value::Currency { amount: *value, currency: Some(c) },
                // A tree built by hand may hold any code (the parser reads only the 192).
                None => Value::Error(CellError::Value),
            },
            // `{GUID}` is the text it spells, braces included.
            Expr::Guid(s) => Value::Text(Arc::clone(s)),
            Expr::Ref(r) => self.eval_ref(r, env),
            Expr::Call(c) => self.eval_call(c, env),
            Expr::Unary(op, x) => {
                let v = self.eval(x, env);
                self.unary(*op, v, env)
            }
            Expr::Percent(x) => {
                // `a%%%`: a run of `%` is a loop, as the parser reads it.
                let mut count = 1usize;
                let mut inner: &Expr = x;
                while let Expr::Percent(y) = inner {
                    count = count.saturating_add(1);
                    inner = y;
                }
                let mut v = self.eval(inner, env);
                for _ in 0..count.min(4096) {
                    if !self.steps(1) {
                        return Value::Error(LOOP_ERROR);
                    }
                    v = self.percent(v, env);
                }
                v
            }
            Expr::Binary(op, a, b) => {
                // A left-leaning chain `a+b+c+...` is walked in a loop: it adds a level to the tree for each term, and a formula
                // may hold 512 of them.
                let mut rights: Vec<(BinaryOp, &Expr)> = Vec::new();
                let mut op = *op;
                let mut right: &Expr = b;
                let mut left: &Expr = a;
                loop {
                    rights.push((op, right));
                    match left {
                        Expr::Binary(op2, a2, b2) => {
                            op = *op2;
                            right = b2;
                            left = a2;
                        }
                        _ => break,
                    }
                }
                let mut acc = self.eval(left, env);
                while let Some((op, rhs)) = rights.pop() {
                    let r = self.eval(rhs, env);
                    acc = self.binary(op, acc, r, env, false);
                }
                acc
            }
        }
    }

    /// `+a` and `-a`: the operand by `vDouble`, in its unit.
    pub(crate) fn unary(&mut self, op: UnaryOp, v: Value, env: &Env) -> Value {
        if v.is_failure() {
            return v;
        }
        match self.read_double_arith(&v, env) {
            Ok(q) => ops::sign(q, op == UnaryOp::Minus),
            Err(e) => e,
        }
    }

    /// `a%`.
    pub(crate) fn percent(&mut self, v: Value, env: &Env) -> Value {
        if v.is_failure() {
            return v;
        }
        match self.read_double_arith(&v, env) {
            Ok(q) => ops::percent(q),
            Err(e) => e,
        }
    }

    /// A binary operator on two values. `call` is true for `_DIV(a, b)`.
    pub(crate) fn binary(&mut self, op: BinaryOp, a: Value, b: Value, env: &Env, call: bool) -> Value {
        // An operand that is already an error comes back unchanged, the leftmost first.
        if a.is_failure() {
            return a;
        }
        if b.is_failure() {
            return b;
        }
        // A colour plus a number stays that colour (`TextBkgnd`'s custom colour entered as a call plus
        // one, and `THEMERESTORE`'s 0).
        if let (BinaryOp::Add, Value::Color(_), Value::Number(_) | Value::Bool(_)) = (op, &a, &b) {
            return a;
        }
        // The number first, when it is 0: 1,950 cells (`FillBkgnd`, `FillForegnd`, `GradientStopColor`) hold calls of `SETATREF` worth 0 before a
        // colour and save that colour and no `E`. Only 0 is attested, so only 0 keeps the colour.
        if let (BinaryOp::Add, Value::Number(n), Value::Color(_)) = (op, &a, &b)
            && n.stored == 0.0
        {
            return b;
        }
        match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => self.binary_arithmetic(op, &a, &b, env, call),
            BinaryOp::Pow => self.binary_power(&a, &b, env),
            BinaryOp::Cat => self.binary_join(&a, &b),
            _ => self.binary_compare(op, &a, &b, env),
        }
    }

    /// The arithmetic operators: both sides by `vDouble`, then `addSub`, `mul` or `div`.
    fn binary_arithmetic(&mut self, op: BinaryOp, a: &Value, b: &Value, env: &Env, call: bool) -> Value {
        let x = match self.read_operand(a, env) {
            Ok(x) => x,
            Err(e) => return e,
        };
        let y = match self.read_operand(b, env) {
            Ok(y) => y,
            Err(e) => return e,
        };
        match op {
            BinaryOp::Add => ops::add_sub(x, y, false),
            BinaryOp::Sub => ops::add_sub(x, y, true),
            BinaryOp::Mul => ops::mul(x, y),
            _ => ops::div(x, y, call),
        }
    }

    /// The power operator: both sides by `vDouble`, then `pow`.
    fn binary_power(&mut self, a: &Value, b: &Value, env: &Env) -> Value {
        let x = match self.read_double_arith(a, env) {
            Ok(x) => x,
            Err(e) => return e,
        };
        let y = match self.read_double_arith(b, env) {
            Ok(y) => y,
            Err(e) => return e,
        };
        ops::pow(x, y)
    }

    /// The join operator: both sides as text, under the text limit and charged for its length.
    fn binary_join(&mut self, a: &Value, b: &Value) -> Value {
        let x = match self.read_text(a) {
            Ok(x) => x,
            Err(e) => return e,
        };
        let y = match self.read_text(b) {
            Ok(y) => y,
            Err(e) => return e,
        };
        if x.len().saturating_add(y.len()) > crate::rules::MAX_TEXT_BYTES {
            return Value::Error(BAD_ARGUMENT_ERROR);
        }
        // Building the join costs its length.
        if !self.work(x.len() + y.len()) {
            return Value::Error(LOOP_ERROR);
        }
        let mut s = String::with_capacity(x.len() + y.len());
        s.push_str(&x);
        s.push_str(&y);
        Value::Text(Arc::from(s))
    }

    /// The comparisons: both sides by `vDouble`, a string that cannot convert counting as 0.
    fn binary_compare(&mut self, op: BinaryOp, a: &Value, b: &Value, env: &Env) -> Value {
        // Two colours compared with `=` compare their bytes, and `<>` is its negation; ordering them is left as it was.
        if let (BinaryOp::Eq | BinaryOp::Ne, Value::Color(x), Value::Color(y)) = (op, a, b) {
            return Value::Bool((x == y) == (op == BinaryOp::Eq));
        }
        let (index_a, index_b) = (self.colour_against_a_number(op, a, b), self.colour_against_a_number(op, b, a));
        let (a, b) = (index_a.as_ref().unwrap_or(a), index_b.as_ref().unwrap_or(b));
        let x = match self.read_double_lenient(a, env) {
            Ok(x) => x,
            Err(e) => return e,
        };
        let y = match self.read_double_lenient(b, env) {
            Ok(y) => y,
            Err(e) => return e,
        };
        Value::Bool(ops::compare(op, x.stored, y.stored))
    }

    /// A colour compared with a number (`<`, `>`, `<=`, `>=`, `=`, `<>`) reads as its index in the drawing's colour table, the fixed palette included, and as 0 where the table does not
    /// hold it. `None` for every other pair.
    fn colour_against_a_number(&mut self, op: BinaryOp, colour: &Value, other: &Value) -> Option<Value> {
        let compared = matches!(op, BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge | BinaryOp::Eq | BinaryOp::Ne);
        let (true, Value::Color(_), Value::Number(_)) = (compared, colour, other) else { return None };
        // The table is read through for the colour, up to its six digits an entry, so that is what the look costs.
        if !self.work(self.doc.colors.len().saturating_mul(8)) {
            return Some(Value::Error(LOOP_ERROR));
        }
        match colour_as_number(self.doc, colour.clone()) {
            Value::Color(_) => Some(Value::num(0.0)),
            number => Some(number),
        }
    }

    /// A call: a qualifier, a name, and arguments. A name the evaluator does not have is [`Value::Unsupported`],
    /// and so is a reserved one.
    fn eval_call(&mut self, c: &Call, env: &Env) -> Value {
        let qualified = match self.qualified(&c.qualifiers, env) {
            Ok(t) => t,
            Err(v) => return v,
        };
        let target: &Env = qualified.as_ref().unwrap_or(env);
        self.eval_call_in(c, env, target)
    }

    /// A call read on `target` (the context its qualifiers made) with its arguments read in `env`, the formula's own.
    pub(crate) fn eval_call_in(&mut self, c: &Call, env: &Env, target: &Env) -> Value {
        let Some(def) = registry::lookup(&c.name) else {
            // A command an action cell asks for when its item was chosen (`action.rs`): queued there, and an unknown function anywhere else.
            if let Some(value) = crate::action::command(self, c, env) {
                return value;
            }
            // A function that does something (opens a file, runs a macro) is no-one's to run in a check of a diagram: its call does nothing, its arguments are not worked out, and it is TRUE.
            // Anywhere else it is an unknown function.
            if self.ctx.opts.validation && crate::eval::dry_runs::expressions::is_action_function(&c.name) {
                return Value::Bool(true);
            }
            return Value::unsupported(&c.name.to_ascii_uppercase());
        };
        if c.args.len() < usize::from(def.min) || (def.max != crate::eval::calls::registry::MANY && c.args.len() > usize::from(def.max)) {
            crate::eval::calls::setf::note_bad_call(&mut self.ctx.calls, c);
            return Value::Error(BAD_ARGUMENT_ERROR);
        }
        let site = Site { call: c, env, target };
        let value = match def.kind {
            Kind::Lazy(f) => f(self, &site),
            Kind::Eager(f) => {
                let mut slots: Vec<Option<Value>> = Vec::with_capacity(c.args.len());
                for arg in &c.args {
                    slots.push(arg.as_ref().map(|e| self.eval(e, env)));
                }
                if !def.sees_failures
                    && let Some(failure) = slots.iter().flatten().find(|v| v.is_failure())
                {
                    return failure.clone();
                }
                f(self, &site, &slots)
            }
        };
        without_nan(value)
    }
}

/// Gives evaluators created by `run` on this thread the caller's allowance. Each charge lives until the evaluator releases it or is dropped.
pub fn with_scratch_allowance<T>(allowance: Arc<dyn ScratchAllowance>, run: impl FnOnce() -> T) -> T {
    struct Restore(Option<Arc<dyn ScratchAllowance>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCRATCH.with(|slot| *slot.borrow_mut() = self.0.take());
        }
    }
    let _restore = Restore(SCRATCH.with(|slot| slot.replace(Some(allowance))));
    run()
}

/// A function's result, with a number that is not a number made `#NUM!`: a number, a currency, a point or a constructor holding one
/// becomes the error, as the arithmetic does.
fn without_nan(value: Value) -> Value {
    let has_nan = match &value {
        Value::Number(q) => q.stored.is_nan(),
        Value::Currency { amount, .. } => amount.is_nan(),
        Value::Point(p) => p.x.stored.is_nan() || p.y.stored.is_nan(),
        Value::Constructor(c) => c.numbers.iter().any(|n| n.is_nan()),
        _ => false,
    };
    if has_nan { Value::Error(CellError::Num) } else { value }
}

/// A number literal as a value: its stored number, unit and dimension.
pub(crate) fn literal_number(n: &Number) -> Value {
    match n.quantity() {
        Some(q) => match *n {
            // `3[cm,D]` is a number in the unit written, shown in the document's default for that measure: stored it is the same.
            Number::Implicit { value, unit, measure } => {
                let q = Quantity::from_value(value, unit);
                let shown_in = match measure {
                    diacraft_formula::ImplicitMeasure::Angle => Unit::AngleDefault,
                    diacraft_formula::ImplicitMeasure::Drawing => Unit::DrawingDefault,
                    diacraft_formula::ImplicitMeasure::Duration => Unit::DurationDefault,
                    diacraft_formula::ImplicitMeasure::Page => Unit::PageDefault,
                    diacraft_formula::ImplicitMeasure::Type => Unit::TypeDefault,
                };
                Value::Number(Quantity::with_dim(q.stored, shown_in, q.dim()))
            }
            _ => Value::Number(q),
        },
        None => match *n {
            // `3 IN^2`: a unit with a power, and `#DIM!` outside -128 to 127.
            Number::Measured { value, unit, power: Some(p) } => match i8::try_from(p) {
                Ok(p8) => match multidimensional(value, unit, p8) {
                    Some(q) => Value::Number(q),
                    None => Value::Error(CellError::Dim),
                },
                Err(_) => Value::Error(CellError::Dim),
            },
            _ => Value::Error(CellError::Value),
        },
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/calc/src/eval/tests.rs"]
mod tests;
