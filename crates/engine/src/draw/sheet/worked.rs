//! Cells that hold a formula and no saved value, read as the picture draws them, for the readers that edit and pick (
//! `docs/commands/themes.md` "Cells with no saved value").
//!
//! A [`Worked`] gives a cell's saved number, or the answer of its formula where no value is saved on the way to it ([`Worked::number_of`],
//! [`diacraft_doc::Resolved::holds_unsaved_formula`]), and asks the theme for a number that holds the marker `Themed`; nothing is written to the
//! document. Its evaluator is made at the first such cell and kept for the reader's life, and the answers are kept per cell. The steps of one
//! operation's readers come from one [`WorkedBudget`], a [`CHUNK`] at a time; past them, or past [`MAX_GIVE_UPS`] cells given up, a cell is read as
//! saved, and an evaluator past [`WORKED_BYTES`] is made again. A formula that gives no [`Answer`] is read by [`Worked::unanswered`], as the renderer
//! reads it. A reader keeps at most [`MAX_ANSWER_TEXT`] bytes of one answer's text and [`MAX_ANSWER_BYTES`] in all; [`counts`] are for the tests.

mod held;
mod row_view;
mod worked_budget;
mod worked_scope;

pub use row_view::RowView;
pub use worked_budget::WorkedBudget;
pub use worked_scope::WorkedScope;

use held::Held;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, CellError, EvalCtx, EvalOptions, Evaluator, OperandMode, Value as Calc};
use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, Document, EffectiveRow, Resolved, Resolver, SectionKey, SheetRef, Value};
use diacraft_geom::GeomRow;
use diacraft_render::CellValue;

/// The steps that all the readers of one operation (a command, the building of a scene) may spend in all on cells that hold a formula and no saved value. **Measured**
/// (`timed_what_a_cell_costs_in_time_and_in_steps`): `=1+1` is 8 steps and 5 microseconds, so a step is some 0.6 microseconds, and `THEMEVAL()` is 25 steps. A page of 30,000 shapes whose
/// nine frame cells are all such formulas is 270,000 cells and 2.2 million steps, and this leaves room for all of them and for three times as much; spent whole, it is some 5 seconds
/// on a page built to spend it, where the 16 million that a first choice gave was 10.
pub const WORKED_STEPS: u64 = 8_000_000;

/// The steps a reader takes from its budget at a time, and the most one formula may spend: a part is some 30 milliseconds (a formula is some ten steps, and a chain of a thousand
/// cells is some eight thousand), and a reader made while another is alive finds the rest. **What a formula that is never answered costs each reader**: a part, and no more than
/// [`MAX_GIVE_UPS`] of them, which is some 0.1 second of a command that reads it again (a query of a drag, which reads the few shapes it looks at and makes a reader or three).
pub const CHUNK: u64 = 50_000;

/// How many cells a reader may give up on (a formula that needed more than a part) before it stops working cells out.
pub const MAX_GIVE_UPS: u32 = 4;

/// The memory, as the evaluator accounts it, that one reader's evaluator may hold in the memo of the cells it has worked out: about 160,000 cells. Past it the evaluator is let go of
/// and made again, and the cell it was working on is tried once more.
pub const WORKED_BYTES: u64 = 128 * 1024 * 1024;

/// The most answers one reader keeps (a cell's address and a number or a short text, some 250 bytes: 100 megabytes at most). Past it the reader works no more cells out and reads the rest
/// as saved, so the memory a reader holds is bounded by the cells and not by the steps (a formula of one node is a few steps, and the steps of a command are millions).
pub const MAX_ANSWERS: usize = 400_000;

/// The longest text of one answer a reader keeps, in bytes. A text a formula gives may be a megabyte (the evaluator's own cap), and a reader keeps its answers, so a text past this is
/// **no answer**: the cell is read by the one rule ([`Worked::unanswered`]), as a formula that gave none. The readers of text cut what they read well short of it (a link's address, a
/// field's value) or refuse it (a constructor's text is read only up to 64 KiB).
pub const MAX_ANSWER_TEXT: usize = 64 * 1024;

/// The most bytes of text answers one reader holds in all. Past it the reader works no more cells out, as it does past [`MAX_ANSWERS`]: the memory a reader holds is bounded by the text
/// it keeps and not by the cells (400,000 answers of 64 KiB would be 25 gigabytes).
pub const MAX_ANSWER_BYTES: usize = 16 * 1024 * 1024;

/// The most evaluators one reader makes again for memory. A reader ends at [`MAX_ANSWERS`] answers, which is some three evaluators' worth of memo, so this is a second bound, for a
/// reader whose cells are each a long chain that fills an evaluator on its own.
const MAX_FLUSHES: u32 = 64;

thread_local! {
    static COUNTS: Cell<Counts> = const { Cell::new(Counts { worked_out: 0, found: 0, unanswered: 0, evaluators: 0, steps: 0 }) };
    static CURRENT: RefCell<Option<WorkedBudget>> = const { RefCell::new(None) };
}

/// What a cell that holds a formula and no saved value works out to. **A formula that gives none of these has no answer** ([`Worked::answer`] is `None`: an error, a function the
/// evaluator lacks, steps that ran out), and every reader reads that cell by the one rule ([`Worked::unanswered`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// A number (a length in inches, an angle in radians, a flag as 0 or 1, as the cells hold them). Never NaN or infinite.
    Number(f64),
    /// A text.
    Text(Arc<str>),
    /// A colour (`RGB(1,2,3)`): the reader of a colour cell takes it, and a reader that wants a number or a text finds none.
    Colour(u8, u8, u8),
    /// The formula answered that it holds **no value**: `#N/A`, which the theme gives for a stop past the end of its list. It is an answer, and
    /// reads as no value; nothing stands in for it, as the picture reads it.
    Empty,
}

/// What the readers of a thread have done, for the tests that hold the work to a number and not to a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Formulas run: the cells worked out.
    pub worked_out: u64,
    /// Answers found again in the table of a reader, which cost a lookup.
    pub found: u64,
    /// Cells left to their saved reading because the steps ran out or the formula needed more than a part.
    pub unanswered: u64,
    /// Evaluators made: one for a reader whatever the number of its cells, and another each time one is let go of for memory.
    pub evaluators: u64,
    /// Steps the formulas spent in all.
    pub steps: u64,
}

/// The evaluator of a reader and what it has answered. Made when the first cell that holds a formula and no saved value is read.
struct State<'a> {
    ev: Option<Evaluator<'a, 'static>>,
    answers: HashMap<(SheetRef, CellAddr), Option<Answer>>,
    /// The budget the steps come from (the scope's when the reader was made in one, found at the first cell, else the reader's own) and what the evaluator holds of it.
    held: Option<Held>,
    give_ups: u32,
    flushes: u32,
    /// The bytes of text the answers hold ([`MAX_ANSWER_BYTES`]).
    text_bytes: usize,
    /// Whether the reader works no more cells out: its budget ran out, or it gave up on too many cells.
    out: bool,
}

/// A reader of the cells that hold a formula and no saved value, of one document. See the [module documentation](self).
pub struct Worked<'a> {
    doc: &'a Document,
    /// The steps taken from the budget at a time, and the most a formula may spend ([`CHUNK`]; a test gives fewer).
    part: u64,
    /// The memory the evaluator may hold ([`WORKED_BYTES`]; a test gives less).
    bytes: u64,
    /// The most answers the reader keeps ([`MAX_ANSWERS`]; a test gives fewer).
    answers: usize,
    state: RefCell<State<'a>>,
    /// How many times a cell that holds a formula and no saved value has been asked for, answered or not ([`Worked::consulted`]).
    consulted: Cell<u64>,
    /// The resolver the stand-in of a cell whose formula gave no value is found with ([`Worked::unanswered`]), made when it is first asked for.
    res: OnceCell<Resolver<'a>>,
    /// The maps the resolvers of this reader start from, for a document that shares its styles and pages with others ([`Worked::sharing`]).
    shared: Option<StylePageMaps>,
}

/// The maps by `ID` of a document part's styles and pages ([`Resolver::style_page_maps`]).
pub(crate) type StylePageMaps = (Rc<HashMap<u32, usize>>, Rc<HashMap<u32, usize>>);

impl<'a> Worked<'a> {
    /// A reader of `doc`. It does nothing until a cell that holds a formula and no saved value is read.
    pub fn new(doc: &'a Document) -> Worked<'a> {
        Worked::with_limits(doc, CHUNK, WORKED_BYTES, MAX_ANSWERS)
    }

    /// A reader that takes `part` steps at a time, lets its evaluator hold `bytes` of memory and keeps `answers` answers at the most: [`Worked::new`] with limits a test can reach.
    pub(crate) fn with_limits(doc: &'a Document, part: u64, bytes: u64, answers: usize) -> Worked<'a> {
        Worked {
            doc,
            part,
            bytes,
            answers,
            state: RefCell::new(State { ev: None, answers: HashMap::new(), held: None, give_ups: 0, flushes: 0, text_bytes: 0, out: false }),
            consulted: Cell::new(0),
            res: OnceCell::new(),
            shared: None,
        }
    }

    /// [`Worked::new`] for a document part that is read with one master after another: the resolver of this reader and that of its evaluator start
    /// from `maps`, so the styles and pages are put in maps once for all the masters.
    pub(crate) fn sharing(doc: &'a Document, maps: &StylePageMaps) -> Worked<'a> {
        Worked { shared: Some(maps.clone()), ..Worked::new(doc) }
    }

    /// A resolver of this reader's document, made now.
    fn fresh_resolver(&self) -> Resolver<'a> {
        match &self.shared {
            Some(maps) => Resolver::sharing(self.doc, maps),
            None => Resolver::new(self.doc),
        }
    }

    /// An evaluator of this reader's document, made now and counted.
    fn fresh_evaluator(&self) -> Evaluator<'a, 'static> {
        count(|c| c.evaluators = c.evaluators.saturating_add(1));
        Evaluator::owning_over(self.fresh_resolver(), context(0, self.bytes))
    }

    /// The document this reader reads.
    pub(crate) fn document(&self) -> &'a Document {
        self.doc
    }

    /// How many times the reader has been asked what a cell that holds a formula and no saved value works out to, whether it worked the cell out, found the answer it had kept or had none.
    /// A reading that leaves this count where it found it read saved cells only: what it gave depends on those cells and the styles and masters they inherit from, and on
    /// nothing else in the document, so it gives the same again for the same cells.
    pub fn consulted(&self) -> u64 {
        self.consulted.get()
    }

    /// The number the cell at `addr` of `sheet` holds, found through `res`: its saved value, or for a cell that holds a formula and no value saved anywhere on the way to it what the
    /// formula works out to. `None` for a cell that is found nowhere, that holds no number, and one whose formula gives none.
    pub fn number_at(&self, res: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
        let found = res.resolve(sheet, addr)?;
        self.number_of(sheet, addr, &found)
    }

    /// [`Worked::number_at`] for a cell the caller has resolved: `found` is what `res.resolve(sheet, addr)` gave. A reader that has the cell of a row at hand (`EffectiveRow`) asks
    /// with the address of the row's cell (`CellAddr { section, row, cell }`). **A value that is the marker `Themed` is asked of the theme** (`themed_number`), as the
    /// picture asks it.
    pub fn number_of(&self, sheet: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> Option<f64> {
        if self.needs_working_out(sheet, addr, found) {
            return match self.answer(sheet, addr) {
                Some(Answer::Number(n)) => Some(n),
                // A text, a colour and "no value" are no number, and nothing stands in for them: the picture reads a number from such a cell as the caller's default.
                Some(_) => None,
                // A value saved on the way (another sheet's answer, which this one has none in place of) stands.
                None => found.value.cell.and_then(|c| c.value.as_ref()).or_else(|| self.unanswered(sheet, addr, found)).and_then(Value::number),
            };
        }
        let value = found.value.cell.and_then(|c| c.value.as_ref())?;
        if value.is_themed() {
            return self.themed_number(sheet, addr);
        }
        value.number()
    }

    /// The number a cell whose value is the marker `Themed` reads as, **the picture's reading** (`crates/render/src/cells/read.rs`):
    /// the theme's answer, the cell's own formula (`THEMEVAL()`) worked out on `sheet`, and where
    /// the theme gives no answer (an error, a function the evaluator lacks, steps that ran out) the root style's cell of the same name. `#N/A`, a
    /// colour and a text are no number. The marker has no number of its own: without this, every reader of this kind would read a themed
    /// `FillPattern` or `LinePattern` as 0, and a draw.io file of a themed drawing would be written with no fill and no line.
    fn themed_number(&self, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
        match self.answer(sheet, addr) {
            Some(Answer::Number(n)) => Some(n),
            Some(_) => None,
            None => self.resolver().resolve(&SheetRef::Style(0), addr)?.value.cell?.value.as_ref()?.number(),
        }
    }

    /// The text the cell at `addr` of `sheet` holds, as [`Worked::number_of`] reads a number: its saved text, or for a cell that holds a formula and no value saved anywhere on the way to
    /// it what the formula works out to (a number as the cell shows it, a colour as `#rrggbb`). `found` is what the resolver gave for the cell. `None` for a cell that holds no value.
    pub fn text_of(&self, sheet: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> Option<String> {
        if self.needs_working_out(sheet, addr, found) {
            return match self.answer(sheet, addr) {
                Some(Answer::Text(t)) => Some(t.to_string()),
                Some(Answer::Number(n)) => Some(n.to_string()),
                Some(Answer::Colour(r, g, b)) => Some(format!("#{r:02x}{g:02x}{b:02x}")),
                Some(Answer::Empty) => None,
                None => found.value.cell.and_then(|c| c.value.as_ref()).or_else(|| self.unanswered(sheet, addr, found)).map(|v| v.text().to_owned()),
            };
        }
        found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
    }

    /// **The question every reader asks of a cell it has resolved** (`calc`'s `Evaluator::needs_working_out`): whether the cell is worked out on its shape in place of read as
    /// saved. It holds a formula and no value anywhere on the way, or a value another sheet saved beside a call that answers for the shape, or such a value of a formula that reads,
    /// through any chain of such cells, a cell that calls one. The first part costs nothing; the rest is asked only of a cache of another
    /// sheet's formula, in the evaluator of the reader, with steps from its budget. **A walk the steps cannot pay for gives no**: the cell is read as saved, and the reader works no
    /// more cells out when it has given up on too many.
    pub fn needs_working_out(&self, sheet: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> bool {
        if found.needs_working_out() {
            return true;
        }
        if !found.inherits_formula_cache() {
            return false;
        }
        let mut borrowed = self.state.borrow_mut();
        let state = &mut *borrowed;
        if state.out {
            return false;
        }
        let at = CellAddress::new(sheet.clone(), addr.clone());
        let held = state.held.get_or_insert_with(|| Held { budget: current().unwrap_or_else(|| WorkedBudget::new(WORKED_STEPS)), steps: 0 });
        let ev = state.ev.get_or_insert_with(|| self.fresh_evaluator());
        let have = ev.steps_left();
        if have < self.part {
            ev.grant_steps(held.budget.take(self.part - have));
        }
        held.steps = ev.steps_left();
        if held.steps == 0 {
            state.out = true;
            return false;
        }
        let reads = ev.needs_working_out(&at, found);
        held.steps = ev.steps_left();
        if ev.stats().budget_exhausted {
            // The walk needed more than a part, or the memory ran out: the evaluator is let go of, and the cell is read as saved.
            state.ev = None;
            held.steps = 0;
            state.give_ups = state.give_ups.saturating_add(1);
            if held.budget.left() == 0 || state.give_ups >= MAX_GIVE_UPS {
                state.out = true;
            }
            return false;
        }
        reads
    }

    /// **The one rule for a formula that cannot be worked out** (an error, a function the evaluator lacks, steps that ran out, a formula that needed
    /// more than a part of them), which is the picture's: the cell reads as a cell that holds no value anywhere on the way, and that is **the root
    /// style's value for a shape's cell that the root style holds** ([`Resolver::root_standin`], the very function the renderer's reading and the
    /// formatting controls call), and the reader's own default for any other. This gives the root's value, if there is one: `found` is what the
    /// resolver gave for the cell, which the caller has found to hold a formula and no saved value. Were the renderer to read a formula that failed
    /// as the root's value and these readers as saved, a cell would be drawn one way and picked, moved or reported another.
    pub fn unanswered(&self, sheet: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> Option<&'a Value> {
        self.resolver().root_standin(sheet, addr, found)?.value.cell?.value.as_ref()
    }

    /// The resolver of this reader's document, made when it is first asked for: the one that finds the stand-in of a cell whose formula gave no value ([`Worked::unanswered`]), and that
    /// the readers that have no resolver of their own (a master's sizes, a page's scale) find their cells with.
    pub(crate) fn resolver(&self) -> &Resolver<'a> {
        self.res.get_or_init(|| self.fresh_resolver())
    }

    /// The number the cell `name`, directly under `sheet`, holds, found by inheritance and read as [`Worked::number_of`] reads it. `None` for a cell found nowhere.
    pub fn number_named(&self, sheet: &SheetRef, name: &str) -> Option<f64> {
        let addr = CellAddr::direct(name);
        let found = self.resolver().resolve(sheet, &addr)?;
        self.number_of(sheet, &addr, &found)
    }

    /// The rows of the section `key` of `sheet` as `geom` rows, as the renderer reads them: a number is saved, or for a cell that holds a formula and no saved value what the formula
    /// works out to (`X` of `Width` and no value is the width, and not 0). `rows` are the section's effective rows; the second number is how many were left out, as for
    /// [`diacraft_render::geom_rows`].
    pub fn geom_rows(&self, sheet: &SheetRef, key: &SectionKey, rows: &[EffectiveRow<'_>]) -> (Vec<GeomRow>, usize) {
        diacraft_render::geom_rows_worked(rows, |row, name, found| {
            // The address is made only for a cell that is a cache of a formula or has none: a cell read as saved costs no clone of the names.
            if !found.needs_working_out() && !found.inherits_formula_cache() {
                return None;
            }
            let addr = CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: name.clone() };
            if !self.needs_working_out(sheet, &addr, found) {
                return None;
            }
            Some(match self.answer(sheet, &addr) {
                Some(Answer::Number(n)) => CellValue::Num(n),
                Some(Answer::Text(t)) => CellValue::Text(t),
                Some(Answer::Colour(r, g, b)) => CellValue::Color(Rgba::rgb(r, g, b)),
                Some(Answer::Empty) => CellValue::Missing,
                // A value saved on the way stands: left to be read as saved.
                None if found.value.cell.is_some() => return None,
                None => self.unanswered(sheet, &addr, found).and_then(Value::number).map_or(CellValue::Missing, CellValue::Num),
            })
        })
    }

    /// The row `row` of the section `section` of `sheet`, read through this reader ([`RowView`]): the cells of a row that a reader of shape data, hyperlinks, a connector's route or a
    /// layer reads by name, each as the picture reads it.
    pub fn row<'r>(&'r self, sheet: &'r SheetRef, section: &'r SectionKey, row: &'r EffectiveRow<'a>) -> RowView<'r, 'a> {
        RowView { worked: self, sheet, section, row }
    }

    /// What the formula of the cell at `addr` of `sheet` works out to, run on that sheet; the caller has found that the cell is one a reader works out
    /// ([`Worked::needs_working_out`]), or the marker `Themed` beside its formula. `None` when the formula gives no number or text (an error, a function the evaluator lacks, a colour), when the steps ran out, and
    /// when the formula needed more than a part of them. Each cell is worked out once.
    pub fn answer(&self, sheet: &SheetRef, addr: &CellAddr) -> Option<Answer> {
        self.consulted.set(self.consulted.get().saturating_add(1));
        let key = (sheet.clone(), addr.clone());
        let mut state = self.state.borrow_mut();
        if let Some(known) = state.answers.get(&key) {
            count(|c| c.found = c.found.saturating_add(1));
            return known.clone();
        }
        if state.out {
            count(|c| c.unanswered = c.unanswered.saturating_add(1));
            return None;
        }
        let mut answer = self.work_out(&mut state, &key);
        if let Some(Answer::Text(text)) = &answer {
            if text.len() > MAX_ANSWER_TEXT {
                // Too long to keep: no answer, and the cell is read by the rule for a formula that gave none.
                count(|c| c.unanswered = c.unanswered.saturating_add(1));
                answer = None;
            } else {
                state.text_bytes = state.text_bytes.saturating_add(text.len());
                if state.text_bytes >= MAX_ANSWER_BYTES {
                    state.out = true;
                }
            }
        }
        state.answers.insert(key, answer.clone());
        // A table that is full is the end of the reader's work: what it holds is what it answers, and the rest is read as saved.
        if state.answers.len() >= self.answers {
            state.out = true;
        }
        answer
    }

    /// Runs the formula of `key`, in an evaluator with steps taken from the budget; lets go of the evaluator, and tries once more with a new one, if the memory it was allowed
    /// ran out, and gives up on the cell if the steps for one formula did.
    fn work_out(&self, state: &mut State<'a>, key: &(SheetRef, CellAddr)) -> Option<Answer> {
        let at = CellAddress::new(key.0.clone(), key.1.clone());
        let held = state.held.get_or_insert_with(|| Held { budget: current().unwrap_or_else(|| WorkedBudget::new(WORKED_STEPS)), steps: 0 });
        for _ in 0..2 {
            let ev = state.ev.get_or_insert_with(|| self.fresh_evaluator());
            // Steps for this formula: up to a part, from the budget.
            let have = ev.steps_left();
            if have < self.part {
                ev.grant_steps(held.budget.take(self.part - have));
            }
            held.steps = ev.steps_left();
            if held.steps == 0 {
                state.out = true;
                count(|c| c.unanswered = c.unanswered.saturating_add(1));
                return None;
            }
            let steps_before = ev.stats().steps;
            let worked = ev.evaluate_worked_out(&at);
            let stats = ev.stats();
            held.steps = ev.steps_left();
            count(|c| {
                c.worked_out = c.worked_out.saturating_add(1);
                c.steps = c.steps.saturating_add(stats.steps.saturating_sub(steps_before));
            });
            if !stats.budget_exhausted {
                return match worked {
                    Some(Calc::Number(q)) if q.stored.is_finite() => Some(Answer::Number(q.stored)),
                    Some(Calc::Bool(b)) => Some(Answer::Number(if b { 1.0 } else { 0.0 })),
                    Some(Calc::Text(t)) => Some(Answer::Text(t)),
                    Some(Calc::Color(c)) => Some(Answer::Colour(c.r, c.g, c.b)),
                    Some(Calc::Error(CellError::Na)) => Some(Answer::Empty),
                    _ => None,
                };
            }
            // The run ended: what the evaluator holds is no use (a budget that ran out stays out), and it is let go of with what it had left, which is nothing.
            state.ev = None;
            held.steps = 0;
            if stats.memory_exhausted && state.flushes < MAX_FLUSHES {
                state.flushes += 1;
                continue;
            }
            break;
        }
        // The budget is dry, or one formula needed more than a part, or the evaluator was let go of twice for one cell: the cell is read as it was before.
        count(|c| c.unanswered = c.unanswered.saturating_add(1));
        state.give_ups = state.give_ups.saturating_add(1);
        if held.budget.left() == 0 || state.give_ups >= MAX_GIVE_UPS || state.flushes >= MAX_FLUSHES {
            state.out = true;
        }
        None
    }
}

impl std::fmt::Debug for Worked<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Worked")
    }
}

/// What the calling thread's readers have done since [`reset_counts`].
pub fn counts() -> Counts {
    COUNTS.with(Cell::get)
}

/// Starts the calling thread's count again from nothing.
pub fn reset_counts() {
    COUNTS.with(|c| c.set(Counts::default()));
}

fn count(change: impl FnOnce(&mut Counts)) {
    COUNTS.with(|c| {
        let mut now = c.get();
        change(&mut now);
        c.set(now);
    });
}

/// The budget of the scope the calling thread is in, if it is in one.
fn current() -> Option<WorkedBudget> {
    CURRENT.with(|current| current.borrow().clone())
}

/// The context the formulas are worked out in: `Live`, so that a cell a formula reads is worked out as well (it may have no saved value either), with the steps given to it a part
/// at a time and a memory of its own.
fn context(steps: u64, bytes: u64) -> EvalCtx {
    EvalCtx::new(EvalOptions { operands: OperandMode::Live, ..EvalOptions::default() }, Budget { steps, bytes })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/sheet/worked/tests.rs"]
mod tests;
