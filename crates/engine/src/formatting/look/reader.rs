//! Reads cells of one document as the renderer does.

use super::super::Rgb;
use super::UnsavedBudget;
use diacraft_calc::{Budget, CellAddress, CellError, EvalCtx, EvalOptions, Evaluator, OperandMode, Value as Calc};
use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, Document, Reading, Resolved, Resolver, RowKey, SheetRef, Value as Held};
use diacraft_render::limits::MAX_THEME_STEPS_PER_FRAME;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

/// A bound on a length a file writes as `1.#INF`: past every page, short of overflowing arithmetic.
const BIG: f64 = 1.0e15;

/// What a cell holds, read for display.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Val {
    Missing,
    Num(f64),
    Colour(Rgb),
    Text(Arc<str>),
}

/// Reads cells of one document as the renderer does.
pub(crate) struct Reader<'a, 'c> {
    pub(super) doc: &'a Document,
    pub res: Resolver<'a>,
    ev: RefCell<Evaluator<'a, 'c>>,
    themed: RefCell<HashMap<(SheetRef, CellAddr), Val>>,
    /// The steps left for the answers that `calc` keeps by look, **beside those of the context the reader was made with**, which any other formula of a themed cell has: a look is a few cells to read,
    /// and a formula is as long as a file writes it.
    look_steps: Cell<u64>,
    /// The context the cells with a formula and no saved value are worked out in, with steps of its own.
    own: RefCell<EvalCtx>,
    /// The command's budget this reader took its steps from, and gives back what it did not spend to when it ends.
    lent: Option<&'c UnsavedBudget>,
}

impl<'a, 'c> Reader<'a, 'c> {
    /// The document the reader reads.
    pub(crate) fn doc(&self) -> &'a Document {
        self.doc
    }

    pub(crate) fn new(doc: &'a Document, ctx: &'c mut EvalCtx) -> Reader<'a, 'c> {
        Reader {
            doc,
            res: Resolver::new(doc),
            ev: RefCell::new(Evaluator::new(doc, ctx)),
            themed: RefCell::new(HashMap::new()),
            look_steps: Cell::new(MAX_THEME_STEPS_PER_FRAME),
            own: RefCell::new(unsaved_ctx(diacraft_render::UNSAVED_STEPS)),
            lent: None,
        }
    }

    /// A reader that takes the steps for the cells with no saved value from `budget`, the command's, and gives back what it does not spend when it ends.
    pub(crate) fn lending(doc: &'a Document, ctx: &'c mut EvalCtx, budget: &'c UnsavedBudget) -> Reader<'a, 'c> {
        let mut reader = Reader::new(doc, ctx);
        *reader.own.get_mut() = unsaved_ctx(budget.left());
        reader.lent = Some(budget);
        reader
    }

    /// What the cell holds **as a saved value would say it**, for the planners that decide what to write: its saved value, found by inheritance, and for a cell that holds a
    /// formula and no value saved anywhere on the way the answer of the formula, worked out as the picture does (`None` when it gives none: an error, a cell the theme
    /// leaves empty). A cell that holds the marker is its marker, as ever: `Themed` is a value the planners ask about.
    pub(crate) fn held(&self, at: &SheetRef, addr: &CellAddr) -> Option<Held> {
        let found = self.res.resolve(at, addr)?;
        if self.needs_working_out(at, addr, &found) { self.worked(at, addr, &found) } else { found.value.cell.and_then(|c| c.value.clone()) }
    }

    /// Whether the cell is worked out on its shape in place of read as saved: it holds a formula and no value, or a cache of another sheet's formula that calls a function
    /// that answers for the shape or reads, through other such cells, one that does (`calc`'s `Evaluator::needs_working_out`). The
    /// first part costs nothing; the rest is asked only of a cache of another sheet's formula, with the steps of the cells with no saved value.
    fn needs_working_out(&self, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> bool {
        if found.needs_working_out() {
            return true;
        }
        if !found.inherits_formula_cache() {
            return false;
        }
        let asked = CellAddress::new(at.clone(), addr.clone());
        let mut own = self.own.borrow_mut();
        self.ev.borrow_mut().needs_working_out_in(&mut own, &asked, found)
    }

    /// What a cell that holds a formula and no saved value works out to, as a value a copy of the cell can hold; `None` for any other cell (it is read as saved) and for a
    /// formula that gives none. `found` is the cell's resolution on `at`.
    pub(crate) fn worked(&self, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> Option<Held> {
        if !self.needs_working_out(at, addr, found) {
            return None;
        }
        match self.val(at, addr) {
            Val::Missing => None,
            Val::Num(n) => Held::from_number(n),
            Val::Colour(c) => Some(Held::from_text(&c.hex())),
            Val::Text(t) => Some(Held::from_text(&t)),
        }
    }

    /// Whether the cell follows the theme: it holds the marker, or a call of the theme's function and no saved value ([`Resolved::reads_theme`]).
    pub(crate) fn reads_theme(&self, at: &SheetRef, addr: &CellAddr) -> bool {
        self.res.resolve(at, addr).is_some_and(|found| found.reads_theme())
    }

    /// Lets go of the answers kept for the cells asked so far: a walk of every shape of a drawing asks none of them again past its shape, and would hold one for each.
    pub(crate) fn forget(&self) {
        self.themed.borrow_mut().clear();
    }

    /// What the cell holds, found by inheritance.
    pub(crate) fn val(&self, at: &SheetRef, addr: &CellAddr) -> Val {
        let Some(found) = self.res.resolve(at, addr) else { return Val::Missing };
        // A formula with no value saved anywhere on the way is worked out, as the renderer does (`crates/render/src/cells/read.rs`): the controls show what
        // the picture draws.
        if self.needs_working_out(at, addr, &found) {
            return self.unsaved(at, addr, &found);
        }
        self.val_found(at, addr, &found)
    }

    /// What the cell found holds, as the file saved it: the root style's value for a shape that finds none.
    fn val_found(&self, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> Val {
        // A shape with no style link of a cell's family finds nothing for it, and reads the root style's value: the one rule (`Resolver::root_standin`) of the renderer and of the
        // readers of the edit commands.
        if let Some(root) = self.res.root_standin(at, addr, found) {
            return self.val_of(at, addr, root.value.cell.and_then(|c| c.value.as_ref()));
        }
        self.val_of(at, addr, found.value.cell.and_then(|c| c.value.as_ref()))
    }

    /// What a cell holds that has a formula and no saved value: the formula, worked out on the sheet that asked with the cells it reads worked out as well, and the
    /// answer kept per cell. A result that is no value leaves the cell as it was read before.
    fn unsaved(&self, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> Val {
        let key = (at.clone(), addr.clone());
        let known = self.themed.borrow().get(&key).cloned();
        if let Some(known) = known {
            return known;
        }
        let asked = CellAddress::new(at.clone(), addr.clone());
        let answer = {
            let mut own = self.own.borrow_mut();
            self.ev.borrow_mut().evaluate_worked_out_in(&mut own, &asked)
        };
        // Steps that ran out on the way give no answer: the cell is read as it was before (the picture does the same, and says so).
        let out_of_steps = self.own.borrow().stats.budget_exhausted;
        let val = match answer {
            _ if out_of_steps => self.val_found(at, addr, found),
            Some(Calc::Number(q)) if q.stored.is_finite() => Val::Num(q.stored),
            Some(Calc::Bool(b)) => Val::Num(if b { 1.0 } else { 0.0 }),
            Some(Calc::Color(c)) => Val::Colour(Rgb(c.r, c.g, c.b)),
            Some(Calc::Text(t)) => Val::Text(t),
            Some(Calc::Error(CellError::Na)) => Val::Missing,
            _ => self.val_found(at, addr, found),
        };
        self.themed.borrow_mut().insert(key, val.clone());
        val
    }

    fn val_of(&self, at: &SheetRef, addr: &CellAddr, value: Option<&diacraft_doc::Value>) -> Val {
        let Some(value) = value else { return Val::Missing };
        match value.reading() {
            Reading::Number(n) => Val::Num(n),
            Reading::Empty => Val::Missing,
            Reading::Infinite { negative } => Val::Num(if negative { -BIG } else { BIG }),
            Reading::Themed => self.themed(at, addr),
            Reading::Text => {
                let text = value.text();
                // A colour is `#rrggbb`: a face called `Decade` is not one, though its letters are hex digits.
                if text.starts_with('#')
                    && let Some(rgba) = Rgba::from_hex(text)
                {
                    Val::Colour(Rgb(rgba.r, rgba.g, rgba.b))
                } else if text.eq_ignore_ascii_case("true") {
                    Val::Num(1.0)
                } else if text.eq_ignore_ascii_case("false") {
                    Val::Num(0.0)
                } else {
                    Val::Text(Arc::from(text))
                }
            }
        }
    }

    /// The theme's answer for a cell whose value is the marker; the root style's cell when the theme cannot answer. `calc` keeps the answer for every sheet the theme reads alike
    /// (`Evaluator::theme_answer`), and the answer of any other formula is kept here per cell.
    fn themed(&self, at: &SheetRef, addr: &CellAddr) -> Val {
        let asked = CellAddress::new(at.clone(), addr.clone());
        if let Some(answer) = self.by_look(&asked) {
            return self.answered(answer, addr);
        }
        let key = (at.clone(), addr.clone());
        let known = self.themed.borrow().get(&key).cloned();
        if let Some(known) = known {
            return known;
        }
        let answer = self.ev.borrow_mut().evaluate(&asked);
        let val = self.answered(answer, addr);
        self.themed.borrow_mut().insert(key, val.clone());
        val
    }

    /// The theme's answer that `calc` keeps for the look of the sheet. What it took is given back to the context out of the steps for such answers, as long as there are any.
    fn by_look(&self, asked: &CellAddress) -> Option<Calc> {
        let mut ev = self.ev.borrow_mut();
        let before = ev.steps_left();
        let answer = ev.theme_answer(asked)?;
        let left = self.look_steps.get();
        let took = before.saturating_sub(ev.steps_left()).min(left);
        ev.grant_steps(took);
        self.look_steps.set(left.saturating_sub(took));
        Some(answer)
    }

    /// What the theme's `answer` for the cell `addr` reads as.
    fn answered(&self, answer: Calc, addr: &CellAddr) -> Val {
        match answer {
            Calc::Number(q) if q.stored.is_finite() => Val::Num(q.stored),
            Calc::Bool(b) => Val::Num(if b { 1.0 } else { 0.0 }),
            Calc::Color(c) => Val::Colour(Rgb(c.r, c.g, c.b)),
            Calc::Text(t) => Val::Text(t),
            Calc::Error(CellError::Na) => Val::Missing,
            _ => self.root_fallback(addr),
        }
    }

    /// What a marker reads as when the theme cannot answer: the root style's cell of the same name, the text colour of any run reading the root's
    /// first row (as the renderer does).
    fn root_fallback(&self, addr: &CellAddr) -> Val {
        let in_character = addr.section.as_ref().is_some_and(|s| s.name.as_str() == "Character");
        let root_row;
        let addr = if in_character && addr.cell.as_str() == "Color" {
            root_row = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
            &root_row
        } else {
            addr
        };
        let Some(value) = self.res.resolve(&SheetRef::Style(0), addr).and_then(|r| r.value.cell?.value.as_ref()) else { return Val::Missing };
        match value.reading() {
            Reading::Number(n) => Val::Num(n),
            Reading::Text if value.text().starts_with('#') => Rgba::from_hex(value.text()).map_or(Val::Missing, |c| Val::Colour(Rgb(c.r, c.g, c.b))),
            _ => Val::Missing,
        }
    }

    /// The number the cell holds, or `default` when it holds none.
    pub(crate) fn num(&self, at: &SheetRef, addr: &CellAddr, default: f64) -> f64 {
        match self.val(at, addr) {
            Val::Num(n) if n.is_finite() => n,
            _ => default,
        }
    }

    /// The characters of a text cell, whatever kind of value they read as: a custom bullet of digits, `true` or `#ff0000` is a number, a truth value or a
    /// colour to [`Reader::val`], and these characters to its reader. Empty for a cell that holds nothing.
    pub(crate) fn text_of(&self, at: &SheetRef, addr: &CellAddr) -> String {
        match self.val(at, addr) {
            Val::Text(text) => text.to_string(),
            Val::Missing => String::new(),
            Val::Num(_) | Val::Colour(_) => {
                let Some(found) = self.res.resolve(at, addr) else { return String::new() };
                let found = self.res.root_standin(at, addr, &found).unwrap_or(found);
                found.value.cell.and_then(|cell| cell.value.as_ref()).map_or_else(String::new, |value| value.text().to_owned())
            }
        }
    }

    /// A colour cell: `#rrggbb`, or an index of the fixed palette or the document's table; an index that names nothing is colour 0.
    #[expect(clippy::cast_possible_truncation, reason = "a palette index is checked from 0 to 1e9 before rounding")]
    pub(crate) fn colour(&self, at: &SheetRef, addr: &CellAddr) -> Option<Rgb> {
        match self.val(at, addr) {
            Val::Colour(c) => Some(c),
            Val::Num(n) => {
                let index = if n.is_finite() && (0.0..1.0e9).contains(&n) { n.round() as i64 } else { 0 };
                let c = self.doc.color(index).or_else(|| self.doc.color(0)).unwrap_or(Rgba::BLACK);
                Some(Rgb(c.r, c.g, c.b))
            }
            Val::Text(_) | Val::Missing => None,
        }
    }
}

impl Drop for Reader<'_, '_> {
    fn drop(&mut self) {
        if let Some(budget) = self.lent
            && let Ok(own) = self.own.try_borrow()
        {
            budget.0.set(own.steps_left());
        }
    }
}

/// The state `calc`'s evaluator borrows for the cells that hold a formula and no saved value: worked out with the cells they read worked out as well, with steps of
/// their own ([`diacraft_render::UNSAVED_STEPS`], as the renderer's frame has) beside the themed cells'.
fn unsaved_ctx(steps: u64) -> EvalCtx {
    EvalCtx::new(EvalOptions { operands: OperandMode::Live, ..EvalOptions::default() }, Budget::with_steps(steps))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/look/reader/probes.rs"]
mod probes;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/look/reader/tests.rs"]
mod tests;
