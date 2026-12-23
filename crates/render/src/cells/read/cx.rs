//! The reading context of one frame: the resolver, the evaluator for themed values, and what the frame has to report.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_calc::{CellAddress, CellError, EvalCtx, Evaluator, Value as Calc};
use diacraft_color::Rgba;
use diacraft_doc::lang::{self, Tag};
use diacraft_doc::{CellAddr, Document, Reading, Resolved, Resolver, RowKey, SheetRef};

use crate::cells::worked::WorkedCache;
use crate::frames::limits::{MAX_THEME_STEPS_PER_SHAPE, MAX_UNSAVED_STEPS_PER_SHAPE};
use crate::frames::skips::{SkipKind, Skips};

use super::{Allowance, Quiet, Val};

/// A bound on a length that a file gives as `1.#INF`: past every page, short of overflowing arithmetic.
const BIG: f64 = 1.0e15;

/// The reading context of one frame: the resolver, the evaluator for themed values, and what the frame has to report.
///
/// **The three `RefCell`s are private, and each is borrowed only inside one method here, for a call that reaches no other of them.** A
/// reading (`val`) may borrow `themed`, `ev` and `skips` one after the other; nothing outside this file can hold one open while it
/// reads (a caller that held `skips` across a read panicked on the second borrow, and 11 of 12 real files drew a blank page). The
/// frame reports through [`Cx::note`] and [`Cx::note_n`], which borrow the list for the length of the count and no longer.
pub(crate) struct Cx<'a, 'c> {
    pub doc: &'a Document,
    pub res: Resolver<'a>,
    ev: RefCell<Evaluator<'a, 'c>>,
    themed: RefCell<HashMap<(SheetRef, CellAddr), Val>>,
    /// Whether something that was kept was let go of for want of room: the table above, or the cells `own` has worked out.
    let_go: Cell<bool>,
    skips: RefCell<Skips>,
    /// How many [`Quiet`]s are held.
    quiet: Cell<u32>,
    /// The language the drawing is read in (`lang::reading_language`), read the first time a run asks for it.
    document_language: OnceCell<Tag>,
    /// The context the cells with a formula and no saved value are worked out in, with steps of its own (`unsaved`). Read operands as worked out.
    own: RefCell<EvalCtx>,
    /// What the earlier frames of this document worked out, when the caller keeps them ([`WorkedCache`]): asked before a cell is worked out, and added to after.
    kept: Option<Arc<WorkedCache>>,
    /// What this reading may spend and keep. Of the steps of the cells `own` is for it spent these less what is left, and they are charged to the cache when the reading ends (`Drop`).
    allowed: Allowance,
    /// The steps not given out yet, of the themed cells and of those `own` is for: each shape has a bound of its own ([`Cx::next_shape`]).
    later: Cell<(u64, u64)>,
}

impl<'a, 'c> Cx<'a, 'c> {
    pub(crate) fn new(doc: &'a Document, ctx: &'c mut EvalCtx) -> Cx<'a, 'c> {
        let allowed = Allowance::of_reading();
        Cx {
            doc,
            res: Resolver::new(doc),
            ev: RefCell::new(Evaluator::new(doc, ctx)),
            themed: RefCell::new(HashMap::new()),
            let_go: Cell::new(false),
            skips: RefCell::new(Skips::default()),
            quiet: Cell::new(0),
            document_language: OnceCell::new(),
            own: RefCell::new(allowed.unsaved_ctx()),
            kept: None,
            allowed,
            later: Cell::new((0, 0)),
        }
    }

    /// This reading with the answers the frames of the document worked out kept in `cache`, **if the cache is for this very document** ([`WorkedCache::is_for`]): the cache
    /// of another document is not used, and a cell is then worked out as it was before there was one.
    ///
    /// The steps for the cells with no saved value are then **the document's**: this reading has no more than the cache has left, and charges the cache what it spends when
    /// it ends, so that the frames of a document spend [`MAX_STEPS_PER_DOCUMENT`](crate::cells::worked::MAX_STEPS_PER_DOCUMENT) in all and not that much each.
    pub(crate) fn with_kept(mut self, cache: Option<&Arc<WorkedCache>>) -> Cx<'a, 'c> {
        self.kept = cache.filter(|c| c.is_for(self.doc)).cloned();
        let steps = self.allowed.unsaved_steps;
        self.with_unsaved_steps(steps)
    }

    /// This reading with `steps` for the cells it works out that have no saved value, **or the cache's if it has fewer left**.
    pub(crate) fn with_unsaved_steps(mut self, steps: u64) -> Cx<'a, 'c> {
        self.allowed.unsaved_steps = self.kept.as_ref().map_or(steps, |cache| steps.min(cache.steps_left()));
        let own = self.allowed.unsaved_ctx();
        self.later.set((self.later.get().0, self.allowed.unsaved_steps.saturating_sub(own.steps_left())));
        *self.own.borrow_mut() = own;
        self
    }

    /// This reading with what `allowed` lets it spend and keep: a frame's, or a share's part of it. The context it was made with is [`Allowance::themed_ctx`]'s.
    pub(crate) fn with(mut self, allowed: Allowance) -> Cx<'a, 'c> {
        self.allowed = allowed;
        self.ev.borrow_mut().keep_theme_answers(allowed.theme_answers);
        self.later.set((allowed.theme_steps.saturating_sub(self.ev.borrow().steps_left()), 0));
        self.with_unsaved_steps(allowed.unsaved_steps)
    }

    /// Another shape begins, and the frame has looked at its clock: the evaluator of the themed cells has [`MAX_THEME_STEPS_PER_SHAPE`] for it, and the other [`MAX_UNSAVED_STEPS_PER_SHAPE`], or what
    /// is left. One that ran out stays out.
    ///
    /// The cells that `own` has worked out are let go of once they take half of its memory: a shape reads its own cells and those of a few others, and a page of any length must not run out of memory
    /// for the shapes it is past.
    pub(crate) fn next_shape(&self) {
        if self.allowed.is_half_full(&self.own.borrow()) {
            self.own.borrow_mut().invalidate();
            self.let_go.set(true);
        }
        let (themed, unsaved) = self.later.get();
        if themed == 0 && unsaved == 0 {
            return;
        }
        let part = |out: bool, most: u64, have: u64, later: u64| if out { 0 } else { most.saturating_sub(have).min(later) };
        let (mut ev, mut own) = (self.ev.borrow_mut(), self.own.borrow_mut());
        let for_themed = part(ev.exhausted(), MAX_THEME_STEPS_PER_SHAPE, ev.steps_left(), themed);
        let for_unsaved = part(own.stats.budget_exhausted, MAX_UNSAVED_STEPS_PER_SHAPE, own.steps_left(), unsaved);
        ev.grant_steps(for_themed);
        own.grant_steps(for_unsaved);
        self.later.set((themed.saturating_sub(for_themed), unsaved.saturating_sub(for_unsaved)));
    }

    /// Whether a share of a walk had too little of anything that [`Allowance`] names, and the walk in order could answer more, or spend fewer steps or more. **Where no share did, the walk in order lets
    /// go of nothing either**: what the shares hold together is less than half of what it may.
    pub(crate) fn fell_short(&self) -> bool {
        let ev = self.ev.borrow();
        ev.exhausted() || ev.theme_answers_full() || self.unsaved_exhausted() || self.let_go.get() || self.allowed.is_half_full(&self.own.borrow())
    }

    /// Whether the steps for the cells with no saved value ran out in this reading.
    pub(crate) fn unsaved_exhausted(&self) -> bool {
        self.own.borrow().stats.budget_exhausted
    }

    /// Notes one thing the frame left out or drew by a stand-in. `first` is built only for the first of its kind, and **after** the list is
    /// let go, so a `first` that reads cells (and meets a themed one, which notes) cannot find the list borrowed.
    pub(crate) fn note(&self, kind: SkipKind, first: impl FnOnce() -> String) {
        self.note_n(kind, 1, first);
    }

    /// Notes a text block drawn by `used` in place of the face `requested` that the machine lacks ([`SkipKind::FaceStandIn`]).
    pub(crate) fn note_face(&self, requested: &str, used: &str) {
        if self.quiet.get() == 0 {
            self.skips.borrow_mut().note_face(requested, used);
        }
    }

    /// Notes a text block with more missing faces than its layout names ([`SkipKind::FaceStandIn`]).
    pub(crate) fn note_faces_unnamed(&self) {
        if self.quiet.get() == 0 {
            self.skips.borrow_mut().note_faces_unnamed();
        }
    }

    /// Keeps the frame from noting anything but that its work ran out ([`SkipKind::WorkLimit`]) while the answer is held: for a second
    /// drawing of what has been drawn and reported already, as a reflection's copy of a shape is.
    pub(crate) fn quietly(&self) -> Quiet<'_> {
        self.quiet.set(self.quiet.get().saturating_add(1));
        Quiet(&self.quiet)
    }

    /// Notes `n` of a kind. See [`Cx::note`].
    pub(crate) fn note_n(&self, kind: SkipKind, n: usize, first: impl FnOnce() -> String) {
        if n == 0 || (self.quiet.get() > 0 && kind != SkipKind::WorkLimit) {
            return;
        }
        let is_first = self.skips.borrow_mut().count(kind, n);
        if is_first {
            let sample = first();
            self.skips.borrow_mut().set_first(kind, sample);
        }
    }

    /// What the frame noted, leaving the list empty.
    pub(crate) fn take_skips(&self) -> Skips {
        self.skips.take()
    }

    /// What the cell at `addr` of `at` holds, found by inheritance.
    pub(crate) fn val(&self, at: &SheetRef, addr: &CellAddr) -> Val {
        let Some(found) = self.res.resolve(at, addr) else {
            // A row or section deleted on the way (`Del`): nothing in it is inherited either.
            return Val::Missing;
        };
        // A formula with no value saved anywhere on the way is worked out first: it is not a cell that finds nothing, and so it does not read the root style's value. So is one
        // whose saved value is another sheet's answer, and one that reads such a cell.
        if self.needs_working_out(at, addr, &found) {
            return self.unsaved(at, addr, &found);
        }
        self.val_found(at, addr, &found)
    }

    /// **The question of this reading about a cell it has resolved** (`calc`'s `Evaluator::needs_working_out`): whether the cell is worked out on its shape in place of read as
    /// saved. The first part of it costs nothing and the rest is asked only of a cache of another sheet's formula, with the steps of the cells with no saved value.
    pub(crate) fn needs_working_out(&self, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> bool {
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

    /// What the cell at `addr` of `at` is worked out to on its shape, when this reading works it out (`needs_working_out`) and the formula gives a value; `None` where it reads the
    /// cell as saved. The reader of the text a field shows (`text.rs`) asks it for the field's `Value`.
    pub(crate) fn worked_value(&self, at: &SheetRef, addr: &CellAddr) -> Option<Calc> {
        let found = self.res.resolve(at, addr)?;
        if !self.needs_working_out(at, addr, &found) {
            return None;
        }
        let asked = CellAddress::new(at.clone(), addr.clone());
        let answer = {
            let mut own = self.own.borrow_mut();
            self.ev.borrow_mut().evaluate_worked_out_in(&mut own, &asked)
        };
        if self.unsaved_exhausted() {
            return None;
        }
        answer.filter(|v| !matches!(v, Calc::Unsupported(_)))
    }

    /// The drawing's language, which a run with no `LangID` anywhere is in.
    pub(crate) fn document_language(&self) -> &Tag {
        self.document_language.get_or_init(|| lang::reading_language(self.doc))
    }

    /// What the cell found holds, as the file saved it: the value of the nearest cell that has one, the root style's for a shape that finds none.
    fn val_found(&self, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> Val {
        // A shape with no style link of a cell's family finds nothing for it, and reads the root style's value: "No Style" is the style
        // every object has (ASSUMED, no spec settles it: real shapes always link up to it). **The one rule** (`Resolver::root_standin`) the readers
        // of the edit commands read a formula that gives no value by as well.
        if let Some(root) = self.res.root_standin(at, addr, found) {
            return self.val_of(at, addr, &root, 0);
        }
        self.val_of(at, addr, found, 0)
    }

    /// What a cell holds that has a formula and no saved value, or a saved value that is another sheet's answer: **the formula is worked out**, on the sheet that asked and with the cells it reads
    /// worked out as well (a cell it reads may have no saved value either), and the answer is kept per cell. A viewer draws what a file saved, and a cell
    /// with no `V` anywhere on the way saved nothing: the formula found by inheritance is all that says what it holds, and a default drawn in its place would
    /// be a value nobody wrote. Written for the `THEMEVAL()` of a style (a file that leaves the value out beside it is drawn themed, as the same formula with the
    /// marker beside it is), and the same for any formula. A result that is no value (an error, a function this evaluator lacks, a kind a drawing does not read) leaves
    /// the cell as it was read before, so nothing a cell held is lost to a formula that cannot be worked out.
    ///
    /// **The cost.** The answer is asked for, in order, of the frame's own table, of the cache of the document ([`WorkedCache`]) and of the formula;
    /// one that was worked out is put in the cache for the frames that follow, so a page is worked out once for as long as the document is the same. The formula is worked
    /// out in a context with steps of its own, and **when those run out the cell is read as it was before, the frame says so
    /// ([`SkipKind::UnsavedUnanswered`]) and nothing is kept of it**: a later frame, with steps of its own, works it out.
    fn unsaved(&self, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> Val {
        let key = (at.clone(), addr.clone());
        // Each borrow ends in the statement that takes it: none is open while the next is taken, or while `val_found` runs.
        let known = self.themed.borrow().get(&key).cloned();
        if let Some(known) = known {
            return known;
        }
        if let Some(kept) = self.kept.as_ref().and_then(|cache| cache.get(&key)) {
            self.keep(key, &kept);
            return kept;
        }
        let asked = CellAddress::new(at.clone(), addr.clone());
        let answer = {
            let mut own = self.own.borrow_mut();
            self.ev.borrow_mut().evaluate_worked_out_in(&mut own, &asked)
        };
        if self.unsaved_exhausted() {
            // The steps ran out on the way: what was worked out is not the cell's answer, so none is kept (the frame reads the cell as it was, and the next works it out).
            self.note(SkipKind::UnsavedUnanswered, || format!("the cell {} of a sheet", addr.cell.as_str()));
            let val = self.val_found(at, addr, found);
            self.keep(key, &val);
            return val;
        }
        let val = answer.as_ref().and_then(answered).unwrap_or_else(|| self.val_found(at, addr, found));
        if let Some(cache) = &self.kept {
            cache.put(key.clone(), val.clone());
        }
        self.keep(key, &val);
        val
    }

    fn val_of(&self, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>, depth: u8) -> Val {
        let value = found.value.cell.and_then(|c| c.value.as_ref());
        let Some(value) = value else {
            return self.default_of(at, found, depth);
        };
        match value.reading() {
            Reading::Number(n) => Val::Num(n),
            Reading::Empty => self.default_of(at, found, depth),
            Reading::Infinite { negative } => Val::Num(if negative { -BIG } else { BIG }),
            Reading::Themed => self.themed(at, addr),
            Reading::Text => {
                let text = value.text();
                // A colour cell's `V` is `#RRGGBB` (`#` and six hex digits in
                // every colour cell of the census). `Rgba::from_hex` takes 3, 6 or 8 bare hex digits as well, so a face called `Bed` or `Decade`, or a
                // layer called `Abc`, read as a colour.
                if text.starts_with('#')
                    && let Some(rgba) = Rgba::from_hex(text)
                {
                    Val::Color(rgba)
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

    /// A cell with no value on the way: the printed formula of the few cells that read one (`Name*factor`), or missing.
    fn default_of(&self, at: &SheetRef, found: &Resolved<'_>, depth: u8) -> Val {
        let Some(formula) = found.default.formula else {
            return Val::Missing;
        };
        // The catalogue's formulas are a cell and a factor; they name each other three deep at most. The depth bound is for a catalogue that
        // changes.
        if depth > 4 {
            return Val::Missing;
        }
        let Some((name, factor)) = formula.split_once('*') else {
            return Val::Missing;
        };
        let Ok(factor) = factor.trim().parse::<f64>() else {
            return Val::Missing;
        };
        let addr = CellAddr::direct(name.trim());
        let Some(base) = self.res.resolve(at, &addr) else {
            return Val::Missing;
        };
        let read = if self.needs_working_out(at, &addr, &base) { self.unsaved(at, &addr, &base) } else { self.val_of(at, &addr, &base, depth + 1) };
        match read {
            Val::Num(n) => Val::Num(n * factor),
            _ => Val::Missing,
        }
    }

    /// The theme's answer for a cell whose value is the marker, which has no number to read: `calc`'s
    /// evaluator runs the cell's own `THEMEVAL()` on the sheet that asked. About a third of page shapes reach it for `FillPattern`, so `calc` keeps the answer for every sheet the
    /// theme reads alike (`Evaluator::theme_answer`), and what it does not keep (any other formula) is kept here per cell. When the theme cannot answer, the cell reads as missing, the
    /// caller's default stands and the frame says so, once for each cell.
    fn themed(&self, at: &SheetRef, addr: &CellAddr) -> Val {
        let asked = CellAddress::new(at.clone(), addr.clone());
        let by_look = self.ev.borrow_mut().theme_answer(&asked);
        if let Some(val) = by_look.as_ref().and_then(answered) {
            return val;
        }
        let key = (at.clone(), addr.clone());
        // Each borrow ends in the statement that takes it: none is open while the next is taken, or while `note` runs.
        let known = self.themed.borrow().get(&key).cloned();
        if let Some(known) = known {
            return known;
        }
        let answer = by_look.unwrap_or_else(|| self.ev.borrow_mut().evaluate(&asked));
        let val = answered(&answer).unwrap_or_else(|| {
            self.note(SkipKind::ThemeUnanswered, || format!("the cell {} of a sheet", addr.cell.as_str()));
            self.theme_fallback(addr)
        });
        self.keep(key, &val);
        val
    }

    /// Keeps what a cell of a sheet reads as, for the next time this reading asks for it. A walk reads the cells of one shape after another and comes back to those of a page or a master alone, so
    /// a full table is emptied: it costs those few again, and the table of a page of any length holds no more than [`Allowance::cells`].
    fn keep(&self, key: (SheetRef, CellAddr), val: &Val) {
        let mut kept = self.themed.borrow_mut();
        if kept.len() >= self.allowed.cells {
            kept.clear();
            self.let_go.set(true);
        }
        kept.insert(key, val.clone());
    }

    /// What a marker reads as when the theme cannot answer:
    /// the root style's cell of the same name, for every cell, the colour cells included. A marker stands for a
    /// `THEMEVAL` call that names no property, and with no theme to answer that call gives the root's cell;
    /// MS-VSDX's no-theme column of colours is for a call that names a property, which `calc` answers when
    /// it runs the cell's formula, and which is never read from here. `calc` answers where it can: where no theme is selected (the root's cell
    /// too), and where the file's theme part holds the entry. What is left here is a file with scheme cells above 0 and no theme part at all,
    /// a part or entry the reader could not read, a custom scheme (65535), and the properties `calc` does not work out.
    fn theme_fallback(&self, addr: &CellAddr) -> Val {
        // The text colour of any `Character` row reads the root's first row, as `calc` does (its `root_cell` for the text colour).
        let in_character = addr.section.as_ref().is_some_and(|s| s.name.as_str() == "Character");
        let root_row;
        let addr = if in_character && addr.cell.as_str() == "Color" {
            root_row = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
            &root_row
        } else {
            addr
        };
        let Some(root) = self.res.resolve(&SheetRef::Style(0), addr) else {
            return Val::Missing;
        };
        let Some(value) = root.value.cell.and_then(|c| c.value.as_ref()) else {
            return Val::Missing;
        };
        match value.reading() {
            Reading::Number(n) => Val::Num(n),
            // A colour, `#RRGGBB`: a root cell that is a face name, and that happens to be made of hex digits, is not one.
            Reading::Text if value.text().starts_with('#') => Rgba::from_hex(value.text()).map_or(Val::Missing, Val::Color),
            _ => Val::Missing,
        }
    }

    // ---- typed readings ----------------------------------------------------------------------------------------------------

    /// The number a cell directly under the sheet holds, 0 when missing.
    pub(crate) fn num(&self, at: &SheetRef, name: &str) -> f64 {
        self.num_or(at, name, 0.0)
    }

    /// As [`Cx::num`], with `default` for a missing cell or one that is not a number.
    pub(crate) fn num_or(&self, at: &SheetRef, name: &str, default: f64) -> f64 {
        self.num_at(at, &CellAddr::direct(name), default)
    }

    pub(crate) fn num_at(&self, at: &SheetRef, addr: &CellAddr, default: f64) -> f64 {
        match self.val(at, addr) {
            Val::Num(n) if n.is_finite() => n,
            Val::Num(_) | Val::Missing | Val::Color(_) | Val::Text(_) => default,
        }
    }

    /// A flag: any value but 0 is set, truth. A missing cell is `default`.
    pub(crate) fn flag(&self, at: &SheetRef, name: &str, default: bool) -> bool {
        self.flag_at(at, &CellAddr::direct(name), default)
    }

    pub(crate) fn flag_at(&self, at: &SheetRef, addr: &CellAddr, default: bool) -> bool {
        match self.val(at, addr) {
            Val::Num(n) => n != 0.0,
            _ => default,
        }
    }

    pub(crate) fn text_at(&self, at: &SheetRef, addr: &CellAddr) -> Option<Arc<str>> {
        match self.val(at, addr) {
            Val::Text(t) => Some(t),
            Val::Num(n) => Some(Arc::from(n.to_string())),
            Val::Color(c) => Some(Arc::from(c.hex())),
            Val::Missing => None,
        }
    }

    /// A colour cell: `#RRGGBB`, or an index of the fixed palette or the document's colour table.
    /// `None` when the cell holds nothing that reads as a colour.
    pub(crate) fn colour(&self, at: &SheetRef, name: &str) -> Option<Rgba> {
        self.colour_at(at, &CellAddr::direct(name))
    }

    pub(crate) fn colour_at(&self, at: &SheetRef, addr: &CellAddr) -> Option<Rgba> {
        match self.val(at, addr) {
            Val::Color(c) => Some(c),
            Val::Num(n) => Some(self.indexed_colour(n)),
            Val::Text(_) | Val::Missing => None,
        }
    }

    /// The colour of the document's table at index `n`. An index that names nothing is colour 0.
    pub(crate) fn indexed_colour(&self, n: f64) -> Rgba {
        self.doc.color(to_index(n)).or_else(|| self.doc.color(0)).unwrap_or(Rgba::BLACK)
    }
}

impl Drop for Cx<'_, '_> {
    /// Charges the cache of the document the steps this reading spent on cells with no saved value. A context that is borrowed (a panic that met it so) is not looked at:
    /// the steps it spent are not charged, which is the most that can be said of a frame that was lost.
    fn drop(&mut self) {
        if let Some(cache) = &self.kept
            && let Ok(own) = self.own.try_borrow()
        {
            cache.spend(self.allowed.unsaved_steps.saturating_sub(self.later.get().1).saturating_sub(own.steps_left()));
        }
    }
}

/// What a formula's result reads as, or `None` for one that is no value of a drawing: an error, a function `calc` lacks, a kind no cell of a picture holds. `#N/A` is the theme's answer that it
/// holds no value, a stop past its entry's list: the row has no colour, which the stop reader drops, and nothing is left unanswered.
fn answered(answer: &Calc) -> Option<Val> {
    Some(match answer {
        Calc::Number(q) if q.stored.is_finite() => Val::Num(q.stored),
        Calc::Bool(b) => Val::Num(if *b { 1.0 } else { 0.0 }),
        Calc::Color(c) => Val::Color(Rgba::rgb(c.r, c.g, c.b)),
        Calc::Text(t) => Val::Text(Arc::clone(t)),
        Calc::Error(CellError::Na) => Val::Missing,
        _ => return None,
    })
}

/// A colour index from a number: whole numbers only, anything else is 0.
fn to_index(n: f64) -> i64 {
    if n.is_finite() && (0.0..1.0e9).contains(&n) { n.round() as i64 } else { 0 }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/cells/read/cx/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/cells/read/cx/fault.rs"]
mod fault;
