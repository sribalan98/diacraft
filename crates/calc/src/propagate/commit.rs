//! Writing a recalculation back: results as cached values, through the document model's `write_batch` under the `Evaluation` origin.
//!
//! A formula cell gets its result as `V`, with `U` and `E` as say, and its formula left exactly as it is. A result that agrees
//! with the saved value is not rewritten, so a second commit changes nothing; an unknown result, a spent budget and the native depth limit write nothing.
//! [`commit`] and [`commit_in`] work out every formula cell of the document or of one page; [`commit_changed`] works out the cells an edit changed and the
//! cells that read them, and **the chain goes on from a cell only if it was written** (`affected.rs`). A pass over the whole page that answers an edit
//! ([`crate::Changes::whole_page`]) is measured from the document the edit started from ([`crate::Changes::since`]). [`write_value`] writes a number
//! through a cell's `BOUND` or `SETATREF`.
//!
//! `docs/recalculation.md`, "Writing the results back", gives the rules, the arcs' `C` and `D`, and what a commit costs.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    CellAddr, CellEdit, CellWrite, DocError, Document, FormulaSlot, Lookup, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef, SheetRef, Text,
    TextPart, Value as DocValue, WriteOrigin, WriteOutcome,
};
use diacraft_formula::{Call, Expr, Number, ends_degrees_literal};
use diacraft_units::{Quantity, Unit, parse_unit};

use crate::eval::calls::setf::{self, SetfEffect};
use crate::eval::reading::cells::{CellEval, CellKind, MAX_MEMO_ENTRIES};
use crate::eval::values::store::{decode, encode, number_text};
use crate::eval::values::value::Value;
use crate::eval::{Budget, CellAddress, EvalCtx, EvalOptions, EvalStats, Evaluator, OperandMode, SetfMode};
use crate::propagate::affected::Affected;
use crate::propagate::changes::Changes;
use crate::propagate::index::ReaderIndex;
use crate::recalc::{for_each_formula_cell, for_each_formula_slot, walk_page, walk_sheets};
use crate::rules::{
    CHARACTER_ROW_MEMO_ENTRIES, COMMIT_ADDS_DIFFERING_INHERITED_CELLS, KEY_BYTES, MAX_SETATREF_CHAIN, MEASURE_MEMO_ENTRIES, MEMO_ENTRY_BYTES,
    PARAGRAPH_ROW_MEMO_ENTRIES,
};

/// How many writes go in one batch.
const CHUNK: usize = 4096;

/// What a commit did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommitReport {
    /// Cells whose cached value or error was written.
    pub written: u64,
    /// Of those, cells that were not in the file: `F` `Inh` cells added for an inherited result that differs from the source's.
    pub added: u64,
    /// Cells whose result agrees with what they hold.
    pub unchanged: u64,
    /// Cells not written because their result is unknown, has no `V` form, or is not a result (the depth limit).
    pub skipped: u64,
    /// Writes the model refused (a deleted row or section).
    pub refused: u64,
    /// Whether the steps or the memory ran out; what was gathered before is still written.
    pub budget_exhausted: bool,
    pub memory_exhausted: bool,
    pub stats: EvalStats,
    /// Formulas the `SETF` calls the commit reached wrote (`setf.rs`): each a cell write of origin `Setf`, whose cell and readers were worked out again.
    pub setf_written: u64,
    /// `SETF` calls whose target held their text already: nothing was written, which is how a call that its own write sets off again comes to rest.
    pub setf_same: u64,
    /// `SETF` calls dropped for the loop budget: past `MAX_SETF_WRITES` writes, past `MAX_SETF_ROUNDS` rounds, past `MAX_SETF_QUEUED` calls in one pass, or
    /// reached by a commit whose budget ran out.
    pub setf_dropped: u64,
    /// `SETF` writes the model refused (a row marked deleted, a limit of a sheet).
    pub setf_refused: u64,
    /// The rounds of `SETF` writes the commit made: each worked out again the cells the one before wrote.
    pub setf_rounds: u64,
}

/// A write that is not yet made: the sheet, and what to write.
pub(crate) struct Pending {
    sheet: SheetRef,
    write: CellWrite,
    added: bool,
}

/// Which sheets a commit works out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every sheet of the document: the document's, the styles', the pages' and masters', and every shape's.
    Document,
    /// The sheet of the page with this `ID` and the shapes of its part, and nothing else. What an edit on that page can have changed, given
    /// that the edit wrote no cell of a master, a style or another page. A frame function reaches no other page; a cell
    /// that names a cell of another page (`Pages[..]`) is read as it is, and worked out by [`crate::commit_changed_across`], which goes after those
    /// (`pages.rs`). A page that is not there gives an empty commit.
    Page(u32),
}

/// What a pass over a scope does with the cells an instance does not hold and inherits from its master.
#[derive(Clone, Copy)]
enum Inherited<'b> {
    /// Each is worked out, and added where its result is not its master's saved value: a recalculation that answers no edit.
    All,
    /// None is, and no master is worked out: a pass that answers an edit and is not told what the edit started from.
    Unknown,
    /// The pass answers an edit that started from this document (`docs/recalculation.md`, "A pass over the whole page that answers an edit").
    Since(&'b Document),
}

/// How a pass works out an inherited cell: whether it leaves the arcs' pairs be, and the evaluator of the document the edit started from when it answers
/// an edit measured from one.
struct Pass<'a, 'd, 'c> {
    arcs_untouched: bool,
    was: Option<&'a mut Evaluator<'d, 'c>>,
}

enum Plan {
    Skip,
    Same,
    Write(CellEdit),
}

enum Redirect {
    /// The formula to rewrite, and the unit its cell shows.
    Bound(Arc<diacraft_formula::Formula>, Unit),
    /// The cell a `SETATREF` names.
    Target(SheetRef, CellAddr),
    Plain,
}

/// What the scanner is inside of, within a `[...]` index.
#[derive(Clone, Copy)]
enum Bracket {
    Start,
    Raw,
    Quoted,
    AfterQuoted,
}

impl CommitReport {
    /// Adds what a later pass of the same commit did.
    pub(crate) fn absorb(&mut self, next: &CommitReport) {
        self.written = self.written.saturating_add(next.written);
        self.added = self.added.saturating_add(next.added);
        self.unchanged = self.unchanged.saturating_add(next.unchanged);
        self.skipped = self.skipped.saturating_add(next.skipped);
        self.refused = self.refused.saturating_add(next.refused);
        self.budget_exhausted |= next.budget_exhausted;
        self.memory_exhausted |= next.memory_exhausted;
        self.stats.absorb(&next.stats);
        self.setf_written = self.setf_written.saturating_add(next.setf_written);
        self.setf_same = self.setf_same.saturating_add(next.setf_same);
        self.setf_dropped = self.setf_dropped.saturating_add(next.setf_dropped);
        self.setf_refused = self.setf_refused.saturating_add(next.setf_refused);
        self.setf_rounds = self.setf_rounds.saturating_add(next.setf_rounds);
    }
}

/// What the evaluator's memo holds, as accounted ([`EvalStats::bytes_peak`]), while [`commit_in`] works out `scope`, found **before** the commit from the formulas the scope holds, so that a
/// caller that must leave room for the commit can refuse a document that would not fit and not find it out half way (the draw.io import's finish, `drawiofile`).
///
/// Every cell with a formula of its own or `Inh` is worked out and kept in the memo until the commit ends: an entry of [`KEY_BYTES`] and [`MEMO_ENTRY_BYTES`]. A `TEXTWIDTH` or a `TEXTHEIGHT`
/// reads the shape's format cells too, and each of those is an entry of the memo as well: [`MEASURE_MEMO_ENTRIES`] of them at the least for a text of one run, and **the cells of each further
/// `Character` row and `Paragraph` row the text's characters use** ([`CHARACTER_ROW_MEMO_ENTRIES`], [`PARAGRAPH_ROW_MEMO_ENTRIES`]: a text of five runs held 54 more than one of one). The
/// memo holds a cell once, so a shape's formats are counted once however many of its formulas measure its text. **It is an estimate, kept under the commit's
/// measure, not over it**: the cells a formula reads that hold no formula (the `Width` an outline's formulas read), the text of a value and the writes a commit makes are not in it, nor are
/// the `Tabs` rows a text names, nor the text a shape takes from its master. A commit holds at most `MAX_MEMO_ENTRIES` entries and works out at most [`Budget::DEFAULT_STEPS`] cells, and the
/// estimate is held to both. The walk reads each formula cell and each text once and never works one out.
pub fn commit_scratch_estimate(doc: &Document, scope: Scope) -> u64 {
    let mut entries: u64 = 0;
    // A formula is shared by every cell the reader made it for: it is read once for each.
    let mut measuring: HashMap<usize, bool> = HashMap::new();
    walk_scope_shapes(doc, scope, &mut |sheet, shape| {
        let mut measures = false;
        for_each_formula_slot(sheet, &mut |slot| {
            entries = entries.saturating_add(1);
            if let FormulaSlot::Local(formula) = slot {
                let key = Arc::as_ptr(formula) as usize;
                if *measuring.entry(key).or_insert_with(|| calls_a_text_measure(&formula.source)) {
                    measures = true;
                }
            }
        });
        if measures {
            entries = entries.saturating_add(measure_entries(shape.and_then(|s| s.text.as_deref())));
        }
    });
    let most = u64::try_from(MAX_MEMO_ENTRIES).unwrap_or(u64::MAX).min(Budget::DEFAULT_STEPS);
    entries.min(most).saturating_mul(KEY_BYTES.saturating_add(MEMO_ENTRY_BYTES))
}

/// Whether the text of a formula names `TEXTWIDTH` or `TEXTHEIGHT`, in any case.
fn calls_a_text_measure(source: &str) -> bool {
    let has = |name: &[u8]| source.as_bytes().windows(name.len()).any(|at| at.eq_ignore_ascii_case(name));
    has(b"TEXTWIDTH") || has(b"TEXTHEIGHT")
}

/// The memoised cells the measures of one shape's formulas hold for its formats, found from its text (`fn_measure.rs`, `build_runs_in`): [`MEASURE_MEMO_ENTRIES`] for the block and the first
/// `Character` and `Paragraph` rows, and for each further row **a run's characters use**, the cells of its row. A row is read for the characters that follow its marker (a stretch of the file's
/// own indentation, which draws nothing, and an empty piece read none), and once however many runs use it; the text before a shape's first marker uses the first marker's row, or row 0.
fn measure_entries(text: Option<&Text>) -> u64 {
    let Some(text) = text else { return MEASURE_MEMO_ENTRIES };
    let first = |pick: fn(&TextPart) -> Option<u32>| text.parts.iter().find_map(pick);
    let first_cp = first(|p| if let TextPart::Cp(i) = p { Some(*i) } else { None });
    let first_pp = first(|p| if let TextPart::Pp(i) = p { Some(*i) } else { None });
    let (mut cp, mut pp) = (None::<u32>, None::<u32>);
    let (mut characters, mut paragraphs): (HashSet<u32>, HashSet<u32>) = (HashSet::new(), HashSet::new());
    for part in &text.parts {
        let body: &str = match part {
            TextPart::Cp(ix) => {
                cp = Some(*ix);
                continue;
            }
            TextPart::Pp(ix) => {
                pp = Some(*ix);
                continue;
            }
            TextPart::Chars(s) => s,
            TextPart::Fld { text, .. } => text,
            _ => continue,
        };
        // As the measure reads them: a stretch of indentation between markers draws nothing, and an empty piece is not a run.
        if body.is_empty() || (body.contains('\n') && body.contains(' ') && body.chars().all(|c| matches!(c, ' ' | '\t' | '\n' | '\r'))) {
            continue;
        }
        characters.insert(cp.or(first_cp).unwrap_or(0));
        paragraphs.insert(pp.or(first_pp).unwrap_or(0));
    }
    let more = |rows: &HashSet<u32>, each: u64| u64::try_from(rows.len().saturating_sub(1)).unwrap_or(u64::MAX).saturating_mul(each);
    MEASURE_MEMO_ENTRIES.saturating_add(more(&characters, CHARACTER_ROW_MEMO_ENTRIES)).saturating_add(more(&paragraphs, PARAGRAPH_ROW_MEMO_ENTRIES))
}

/// What a pending write holds, as accounted: the cell's key and the text of `V`.
fn pending_bytes(edit: &CellEdit) -> u64 {
    KEY_BYTES
        + match edit {
            CellEdit::Cached { value, .. } => value.text().len() as u64,
            _ => 0,
        }
}

/// Calls `f` with each sheet of `scope`.
fn walk_scope(doc: &Document, scope: Scope, f: &mut dyn FnMut(&SheetRef, &diacraft_doc::Sheet)) {
    match scope {
        Scope::Document => walk_sheets(doc, f),
        Scope::Page(id) => walk_page(doc, id, f),
    }
}

/// Calls `f` with each sheet of `scope` that [`walk_scope`] names, and with the shape that holds it where it is a shape's: no path is made for each shape, for the estimate reads a shape's text
/// and nothing of where the shape is.
fn walk_scope_shapes(doc: &Document, scope: Scope, f: &mut dyn FnMut(&diacraft_doc::Sheet, Option<&Shape>)) {
    fn part(top: &ShapeList, f: &mut dyn FnMut(&diacraft_doc::Sheet, Option<&Shape>)) {
        let mut stack: Vec<(&ShapeList, usize)> = vec![(top, 0)];
        while let Some((list, next)) = stack.last_mut() {
            let Some(shape) = list.get(*next) else {
                stack.pop();
                continue;
            };
            *next += 1;
            f(&shape.sheet, Some(&**shape));
            if stack.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                stack.push((&shape.children, 0));
            }
        }
    }
    match scope {
        Scope::Document => {
            f(&doc.sheet, None);
            for style in doc.styles.iter() {
                f(&style.sheet, None);
            }
            for page in doc.pages.iter() {
                f(&page.sheet, None);
                part(&page.shapes, f);
            }
            for master in doc.masters.iter() {
                f(&master.sheet, None);
                part(&master.shapes, f);
            }
        }
        Scope::Page(id) => {
            if let Some(page) = doc.page(id) {
                f(&page.sheet, None);
                part(&page.shapes, f);
            }
        }
    }
}

/// Works out every formula cell of `doc` live and writes the results back (`docs/recalculation.md`, "What is written"). The document is changed only by
/// those writes.
pub fn commit(doc: &mut Document, budget: &Budget, options: EvalOptions) -> CommitReport {
    commit_in(doc, budget, options, Scope::Document)
}

/// [`commit`] for the sheets of `scope`: an editing command works out the page it edited and not the document. Formulas outside the scope
/// are read as they are when a formula in it names them, and are not written.
pub fn commit_in(doc: &mut Document, budget: &Budget, options: EvalOptions, scope: Scope) -> CommitReport {
    let (mut report, effects) = commit_scope(doc, budget, options.clone(), scope, false, Inherited::All);
    // The `SETF` calls the working-out reached write when it has ended, and what they changed is worked out again (`setf.rs`).
    setf::settle(doc, budget, effects, &mut report, &mut |doc, left, _| commit_scope(doc, left, options.clone(), scope, false, Inherited::Unknown));
    report
}

/// [`commit_in`], and with `arcs_untouched` a pass that leaves the `C` and `D` of every elliptical arc as the file has them, unworked: the edit it
/// answers changed no argument of one (`Changes::arcs_untouched`). `inherited` says what is done with the cells the instances inherit.
fn commit_scope(
    doc: &mut Document,
    budget: &Budget,
    options: EvalOptions,
    scope: Scope,
    arcs_untouched: bool,
    inherited: Inherited<'_>,
) -> (CommitReport, Vec<SetfEffect>) {
    let options = EvalOptions { operands: OperandMode::Live, ..options };
    let mut report = CommitReport::default();
    let mut pending: Vec<Pending> = Vec::new();
    let mut ctx = EvalCtx::new(options.clone(), *budget);
    {
        let snapshot: &Document = doc;
        let mut ev = Evaluator::new(snapshot, &mut ctx);
        walk_scope(snapshot, scope, &mut |sheet, data| {
            for_each_formula_cell(data, |addr, _| {
                work_real(&mut ev, snapshot, sheet, addr, &mut report, &mut pending, arcs_untouched);
            });
        });
        match inherited {
            Inherited::All if COMMIT_ADDS_DIFFERING_INHERITED_CELLS => {
                add_inherited(&mut ev, snapshot, scope, &mut report, &mut pending, arcs_untouched, None);
            }
            Inherited::Since(before) => {
                // The document before is worked out with an evaluator of its own, whose work is charged to this one's budget as it is done.
                // It writes nothing, so a `SETF` there is 0 and queues nothing.
                let mut was_ctx = EvalCtx::new(EvalOptions { setf: SetfMode::Inert, ..options }, *budget);
                let mut was = Evaluator::new(before, &mut was_ctx);
                work_sources(&mut ev, &mut was, snapshot, scope, &mut report, &mut pending);
                if COMMIT_ADDS_DIFFERING_INHERITED_CELLS {
                    add_inherited(&mut ev, snapshot, scope, &mut report, &mut pending, arcs_untouched, Some(&mut was));
                }
            }
            Inherited::All | Inherited::Unknown => {}
        }
    }
    report.stats = ctx.stats;
    report.budget_exhausted = ctx.stats.budget_exhausted;
    report.memory_exhausted = ctx.stats.memory_exhausted;
    report.setf_dropped = ctx.setf_dropped;
    crate::work::committed(report.stats.steps);
    apply(doc, pending, &mut report);
    (report, std::mem::take(&mut ctx.setf))
}

/// [`commit_in`] for what an edit changed on page `page` ([`Changes`], from [`crate::changes_between`]): the cells it wrote and the cells that
/// read them, transitively, and no others (`docs/recalculation.md`, "What reads what"). A cell not worked out keeps its saved value and its text,
/// byte for byte, whatever this evaluator would give for it; a cell that is worked out is written only where the result differs, as
/// in [`commit_in`]. When `changes` says [`Changes::whole_page`] every formula cell of the page is worked out, as `commit_in` with [`Scope::Page`] does, and the
/// cells the instances inherit and the masters' cells as `docs/recalculation.md` says, measured from [`Changes::since`].
pub fn commit_changed(doc: &mut Document, budget: &Budget, options: EvalOptions, page: u32, changes: &Changes) -> CommitReport {
    commit_changed_with(&mut ReaderIndex::new(), doc, budget, options, page, changes)
}

/// [`commit_changed`] with a [`ReaderIndex`]: what reads what through other sheets is found once for the page and kept in `index`, and an edit puts
/// right what it read of the sheets it replaced and no more, so that what an edit costs is what it touched and not every formula of the page
/// The index is brought up to date with `doc` by what is different from the page it was made for, whatever edits there were between, so a
/// caller keeps one index for a document and gives it to each commit; an index made for another page or another document is made again. The cells
/// worked out and written are the cells `commit_changed` works out and writes, in the same order (`affected/tests.rs` holds the two to it).
pub fn commit_changed_with(
    index: &mut ReaderIndex,
    doc: &mut Document,
    budget: &Budget,
    options: EvalOptions,
    page: u32,
    changes: &Changes,
) -> CommitReport {
    let (mut report, effects) = changed_pass(index, doc, budget, options.clone(), page, changes);
    // The `SETF` calls the working-out reached write when it has ended, and the cells they wrote and what reads them are worked out again (`setf.rs`).
    setf::settle(doc, budget, effects, &mut report, &mut |doc, left, written| written_pass(index, doc, left, &options, page, written));
    report
}

/// The page a sheet is the sheet of, or of one of the shapes of: none for the document's, a master's and a style's.
fn page_of(sheet: &SheetRef) -> Option<u32> {
    match sheet {
        SheetRef::Page(id) => Some(*id),
        SheetRef::Shape(at) => match at.owner {
            Owner::Page(page) => Some(page),
            _ => None,
        },
        SheetRef::Document | SheetRef::Master(_) | SheetRef::Style(_) => None,
    }
}

/// The pass that works out what the `SETF` calls of one round wrote: the cells of `page` and what reads them, as an edit's pass does; a cell of **another page** (a call that a cell of
/// that page reached through `Pages[..]` made) in a pass of that page, so that its value and what reads it are worked out and not left as they were, with an index
/// made for it; and the whole of `page` when a write is to a sheet no page holds (the document's, a master's, a style's) or to a page the document has not, as before. **A cell written on a
/// sheet no page holds is then worked out itself, with what reads it** on that sheet, the other such sheets and every page (the pass over `page` works out no cell of it). The
/// reports are added, and the calls the passes queued go on to the next round.
fn written_pass(
    index: &mut ReaderIndex,
    doc: &mut Document,
    left: &Budget,
    options: &EvalOptions,
    page: u32,
    written: Vec<(SheetRef, CellAddr)>,
) -> (CommitReport, Vec<SetfEffect>) {
    let mut here: Vec<(SheetRef, CellAddr)> = Vec::new();
    let mut elsewhere: Vec<(u32, Vec<(SheetRef, CellAddr)>)> = Vec::new();
    let mut unpaged: Vec<(SheetRef, CellAddr)> = Vec::new();
    let mut whole_page = false;
    for cell in written {
        match page_of(&cell.0) {
            Some(own) if own == page => here.push(cell),
            Some(other) if doc.page(other).is_some() => match elsewhere.iter_mut().find(|(known, _)| *known == other) {
                Some((_, cells)) => cells.push(cell),
                None => elsewhere.push((other, vec![cell])),
            },
            held => {
                if held.is_none() {
                    unpaged.push(cell.clone());
                }
                whole_page = true;
                here.push(cell);
            }
        }
    }
    let next = Changes { whole_page, cells: here, ..Changes::default() };
    let (mut report, mut effects) = changed_pass(index, doc, left, options.clone(), page, &next);
    if !unpaged.is_empty() {
        let left = Budget { steps: left.steps.saturating_sub(report.stats.steps), bytes: left.bytes };
        let (more, queued) = changed_pass(index, doc, &left, options.clone(), page, &Changes { cells: unpaged, ..Changes::default() });
        report.absorb(&more);
        effects.extend(queued);
    }
    for (other, cells) in elsewhere {
        let left = Budget { steps: left.steps.saturating_sub(report.stats.steps), bytes: left.bytes };
        if left.steps == 0 {
            report.budget_exhausted = true;
            break;
        }
        let (more, queued) = changed_pass(&mut ReaderIndex::new(), doc, &left, options.clone(), other, &Changes { cells, ..Changes::default() });
        report.absorb(&more);
        effects.extend(queued);
    }
    (report, effects)
}

/// One pass of [`commit_changed_with`]: what [`commit_changed_with`] was before it made `SETF` writes, and the writes the cells it worked out asked for.
fn changed_pass(
    index: &mut ReaderIndex,
    doc: &mut Document,
    budget: &Budget,
    options: EvalOptions,
    page: u32,
    changes: &Changes,
) -> (CommitReport, Vec<SetfEffect>) {
    if changes.whole_page || doc.page(page).is_none() {
        let inherited = match changes.since.document() {
            Some(before) if changes.whole_page => Inherited::Since(before),
            _ => Inherited::Unknown,
        };
        return commit_scope(doc, budget, options, Scope::Page(page), changes.whole_page && changes.arcs_untouched, inherited);
    }
    let options = EvalOptions { operands: OperandMode::Live, ..options };
    let mut report = CommitReport::default();
    let mut pending: Vec<Pending> = Vec::new();
    let mut ctx = EvalCtx::new(options, *budget);
    // Whether any cell was found to work out: a commit that is `only_if_read` and found none is not counted.
    let mut worked = false;
    if !changes.is_empty() {
        let snapshot: &Document = doc;
        let mut ev = Evaluator::new(snapshot, &mut ctx);
        let mut work = Affected::new(&mut ev, snapshot, page, changes, &mut *index);
        while let Some((sheet, addr)) = work.next() {
            worked = true;
            if ev.ctx.stats.budget_exhausted {
                break;
            }
            // A cell the sheet does not hold is one it inherits from its master: written only if its result differs from the master's saved
            // value. One it holds is written if its result differs from the one it saved.
            let held = ev.res.sheet(&sheet).map(|own| ev.res.lookup(own, &addr));
            let wrote = match held {
                Some(Lookup::Found(_)) => work_real(&mut ev, snapshot, &sheet, addr.clone(), &mut report, &mut pending, false),
                Some(Lookup::Missing) if COMMIT_ADDS_DIFFERING_INHERITED_CELLS => {
                    work_inherited(&mut ev, snapshot, &sheet, addr.clone(), &mut report, &mut pending, false)
                }
                _ => false,
            };
            // Only a cell whose value is to be written has changed: the cells that read it are next. A cell that comes out as it was, or that
            // this evaluator cannot work out, keeps its readers as the file had them.
            if wrote {
                work.changed(&mut ev, &(sheet, addr));
            }
        }
    }
    index.finish();
    report.stats = ctx.stats;
    report.budget_exhausted = ctx.stats.budget_exhausted;
    report.memory_exhausted = ctx.stats.memory_exhausted;
    report.setf_dropped = ctx.setf_dropped;
    if worked || !changes.only_if_read {
        crate::work::committed(report.stats.steps);
    }
    apply(doc, pending, &mut report);
    (report, std::mem::take(&mut ctx.setf))
}

/// Works out one cell the sheet holds and plans the write its result calls for. → whether a write was planned.
///
/// **An elliptical arc's `C` and `D`** (`_ELLIPSE_THETA`, `_ELLIPSE_ECC`) are the application's own pair for the arguments the file was saved with, and
/// the rule differs from it raw in 2.6% of the angles and 0.5% of the ratios. So a pass that answers an edit which changed
/// no argument of an arc (`arcs_untouched`) does not work them out at all, and any other leaves a saved pair alone when the pair the rule gives names
/// the same ellipse (`compare::names_the_saved_ellipse`: the other end of an axis, the other axis with the reciprocal, a circle at any angle). A pair
/// that names another ellipse is written, as a resize calls for.
pub(crate) fn work_real(
    ev: &mut Evaluator<'_, '_>,
    snapshot: &Document,
    sheet: &SheetRef,
    addr: CellAddr,
    report: &mut CommitReport,
    pending: &mut Vec<Pending>,
    arcs_untouched: bool,
) -> bool {
    if ev.ctx.stats.budget_exhausted {
        return false;
    }
    let at = CellAddress { sheet: sheet.clone(), addr: addr.clone() };
    if arcs_untouched && crate::compare::is_arc_pair_cell(ev, &at) {
        report.unchanged += 1;
        return false;
    }
    let outcome = ev.evaluate_cell(&at);
    // A spent budget and a met depth limit are not results: nothing is written for them (a healthy cell does not get `#VALUE!`).
    if ev.ctx.stats.budget_exhausted {
        return false;
    }
    let plan = plan_write(snapshot, &outcome);
    let plan = if matches!(plan, Plan::Write(_)) && crate::compare::names_the_saved_ellipse(ev, &at, &outcome) { Plan::Same } else { plan };
    match plan {
        Plan::Skip => report.skipped += 1,
        Plan::Same => report.unchanged += 1,
        Plan::Write(edit) => {
            if ev.ctx.hold_bytes(pending_bytes(&edit)) {
                pending.push(Pending { sheet: sheet.clone(), write: CellWrite { addr, edit, origin: WriteOrigin::Evaluation }, added: false });
                return true;
            }
        }
    }
    false
}

/// Works out one cell an instance does not hold and inherits from its master shape, and plans to add it when its result differs from the master's.
/// → whether a write was planned.
pub(crate) fn work_inherited(
    ev: &mut Evaluator<'_, '_>,
    snapshot: &Document,
    sheet: &SheetRef,
    addr: CellAddr,
    report: &mut CommitReport,
    pending: &mut Vec<Pending>,
    arcs_untouched: bool,
) -> bool {
    work_inherited_in(ev, Pass { arcs_untouched, was: None }, snapshot, sheet, addr, report, pending)
}

/// [`work_inherited`] for a [`Pass`]: measured from the document before, the cell is planned only where the edit changed its result, and only where that
/// result is not what the master's own cell works out to either (`docs/recalculation.md`, "A pass over the whole page that answers an edit").
fn work_inherited_in(
    ev: &mut Evaluator<'_, '_>,
    pass: Pass<'_, '_, '_>,
    snapshot: &Document,
    sheet: &SheetRef,
    addr: CellAddr,
    report: &mut CommitReport,
    pending: &mut Vec<Pending>,
) -> bool {
    let SheetRef::Shape(shape) = sheet else { return false };
    if !matches!(shape.owner, Owner::Page(_)) || ev.ctx.stats.budget_exhausted {
        return false;
    }
    let Ok(Some(step)) = ev.res.master_step(shape) else { return false };
    let master_sheet = SheetRef::Shape(step.shape);
    let at = CellAddress { sheet: sheet.clone(), addr: addr.clone() };
    // An arc's pair is left as its master holds it, as `work_real` leaves a saved one.
    if pass.arcs_untouched && crate::compare::is_arc_pair_cell(ev, &at) {
        return false;
    }
    let outcome = ev.evaluate_cell(&at);
    if ev.ctx.stats.budget_exhausted {
        return false;
    }
    let Plan::Write(edit) = plan_write_inherited(ev, snapshot, &outcome, &master_sheet, &addr) else { return false };
    if crate::compare::names_the_saved_ellipse(ev, &at, &outcome) {
        return false;
    }
    if let Some(was) = pass.was {
        if !changed_by_edit(ev, was, &at, &outcome) {
            return false;
        }
        // The master's cell is worked out in this pass where the edit changed it: a result equal to what it works out to is the master's after the pass.
        let source = ev.evaluate_cell(&CellAddress { sheet: master_sheet, addr: addr.clone() });
        if ev.ctx.stats.budget_exhausted || same_result(snapshot, &source, &outcome) {
            return false;
        }
    }
    if !ev.ctx.hold_bytes(pending_bytes(&edit)) {
        return false;
    }
    report.added += 1;
    pending.push(Pending { sheet: sheet.clone(), write: CellWrite { addr, edit, origin: WriteOrigin::Evaluation }, added: true });
    true
}

/// Whether a unit is one that says what kind a value is, as opposed to one that says how a number is shown: the first is written, the
/// second is left as the cell had it (the stored number does not depend on it).
fn is_kind_unit(u: &str) -> bool {
    matches!(u, "DATE" | "CY" | "PNT" | "NURBS" | "POLYLINE" | "MULTIDIM" | "STR" | "BOOL")
}

/// The `U` to write with a result: its kind's unit, and for a free cell (`User`, `Prop`, `Scratch`) the unit of a length too. A cell with a unit of its own kind (`Width`) is not given one: the stored
/// number does not depend on it.
///
/// **The unit is the written cell's own, whatever the cell it takes its formula from says** (a text in `V` with no `U` is no text to a program that reads the `U`): an
/// instance's cell that holds a cached result beside `F="Inh"` says `STR`, `DATE` or `BOOL` itself, though its master's cell says it too. Writing a unit a cell holds already changes nothing.
fn unit_to_write(encoded: Option<&str>, typed: bool) -> Option<Arc<str>> {
    encoded.filter(|u| is_kind_unit(u) || !typed).map(Arc::from)
}

/// What a worked-out cell calls for.
fn plan_write(doc: &Document, outcome: &CellEval) -> Plan {
    if !matches!(outcome.kind, CellKind::Formula) || outcome.default_formula || outcome.unsupported.is_some() || outcome.depth_limit_hits > 0 {
        return Plan::Skip;
    }
    // A `Themed` value and a date past the year 9999 are the file's, and a recalculation without the theme does not replace them.
    if matches!(outcome.saved, Some(Value::Unsupported(_))) {
        return Plan::Skip;
    }
    match &outcome.raw {
        Value::Unsupported(_) => Plan::Skip,
        Value::Error(e) => {
            // The value stays as it was, byte for byte, and the error is recorded. A cell with no value to
            // keep carries nothing.
            let Some(kept) = &outcome.saved_value else { return Plan::Skip };
            if outcome.saved_error == Some(*e) {
                return Plan::Same;
            }
            Plan::Write(CellEdit::Cached { value: kept.clone(), error: Some(Arc::from(e.text())), unit: None })
        }
        value => {
            let Some(enc) = encode(value) else { return Plan::Skip };
            let agrees = outcome.saved.as_ref().is_some_and(|saved| crate::compare::agrees(doc, saved, value));
            if agrees {
                return match (&outcome.saved_error, &outcome.saved_value) {
                    (None, _) => Plan::Same,
                    // The result is what the file holds, and a stale `E` is on it: only the `E` goes, and `V` keeps its text.
                    (Some(_), Some(kept)) => Plan::Write(CellEdit::Cached { value: kept.clone(), error: None, unit: None }),
                    (Some(_), None) => Plan::Skip,
                };
            }
            let unit = unit_to_write(enc.u.as_deref(), outcome.typed);
            Plan::Write(CellEdit::Cached { value: DocValue::from_text(&enc.v), error: None, unit })
        }
    }
}

/// The cells an instance inherits from its master's formulas and does not hold, whose result differs from the master's saved value. With `was`, the
/// evaluator of the document an edit started from, only those whose result the edit changed ([`work_inherited_in`]).
fn add_inherited(
    ev: &mut Evaluator<'_, '_>,
    doc: &Document,
    scope: Scope,
    report: &mut CommitReport,
    pending: &mut Vec<Pending>,
    arcs_untouched: bool,
    mut was: Option<&mut Evaluator<'_, '_>>,
) {
    walk_scope(doc, scope, &mut |sheet, own| {
        let SheetRef::Shape(at) = sheet else { return };
        if !matches!(at.owner, Owner::Page(_)) || ev.ctx.stats.budget_exhausted {
            return;
        }
        let Ok(Some(step)) = ev.res.master_step(at) else { return };
        let master_sheet = SheetRef::Shape(step.shape.clone());
        let Some(master) = ev.res.sheet(&master_sheet) else { return };
        let mut candidates: Vec<CellAddr> = Vec::new();
        for_each_formula_cell(master, |addr, _| candidates.push(addr));
        for addr in candidates {
            if ev.ctx.stats.budget_exhausted || !ev.steps(1) {
                return;
            }
            if !matches!(ev.res.lookup(own, &addr), Lookup::Missing) {
                continue;
            }
            let pass = Pass { arcs_untouched, was: was.as_deref_mut() };
            work_inherited_in(ev, pass, doc, sheet, addr, report, pending);
        }
    });
}

/// The formula cells of the master shapes the instances of `scope` inherit from (their master steps), each worked out where the edit changed its result
/// (it differs from the one it has in the document before, `was`) and written as a cell the master holds is ([`work_real`]): an instance that leaves the
/// cell to its master reads the new value through it. A master cell the edit did not change keeps the value its file saved, whatever this evaluator gives
/// for it. Each master shape is listed once, its key held memory as accounted.
fn work_sources(
    ev: &mut Evaluator<'_, '_>,
    was: &mut Evaluator<'_, '_>,
    doc: &Document,
    scope: Scope,
    report: &mut CommitReport,
    pending: &mut Vec<Pending>,
) {
    let mut listed: HashSet<ShapeRef> = HashSet::new();
    let mut sources: Vec<ShapeRef> = Vec::new();
    walk_scope(doc, scope, &mut |sheet, _| {
        let SheetRef::Shape(at) = sheet else { return };
        if !matches!(at.owner, Owner::Page(_)) || ev.ctx.stats.budget_exhausted {
            return;
        }
        let Ok(Some(step)) = ev.res.master_step(at) else { return };
        if listed.contains(&step.shape) || !ev.ctx.hold_bytes(2 * KEY_BYTES) {
            return;
        }
        listed.insert(step.shape.clone());
        sources.push(step.shape);
    });
    for shape in sources {
        let sheet = SheetRef::Shape(shape);
        let Some(data) = ev.res.sheet(&sheet) else { continue };
        let mut cells: Vec<CellAddr> = Vec::new();
        for_each_formula_cell(data, |addr, _| cells.push(addr));
        for addr in cells {
            if ev.ctx.stats.budget_exhausted || !ev.steps(1) {
                return;
            }
            let at = CellAddress { sheet: sheet.clone(), addr: addr.clone() };
            let now = ev.evaluate_cell(&at);
            if !ev.ctx.stats.budget_exhausted && changed_by_edit(ev, was, &at, &now) {
                work_real(ev, doc, &sheet, addr, report, pending, false);
            }
        }
    }
}

/// Whether the edit changed what `at` works out to: what it works out to now (`now`) and in the document the edit started from (`was`) are not the same
/// result. A sheet that is not the same shape there (another `ID`, master, master shape or `Del` at its place, or nothing) changed. The work done in the
/// document before is charged to `ev`'s budget; when either budget runs out the answer is no, and `ev`'s is spent.
fn changed_by_edit(ev: &mut Evaluator<'_, '_>, was: &mut Evaluator<'_, '_>, at: &CellAddress, now: &CellEval) -> bool {
    if !same_sheet(ev.doc, was.doc, &at.sheet) {
        return !ev.ctx.stats.budget_exhausted;
    }
    let (steps, held) = (was.ctx.stats.steps, was.ctx.bytes_held());
    let then = was.evaluate_cell(at);
    let used = was.ctx.stats.steps.saturating_sub(steps);
    let grown = was.ctx.bytes_held().saturating_sub(held);
    if !ev.ctx.take_steps(used) || !ev.ctx.account_peer_bytes(grown) {
        return false;
    }
    if was.ctx.stats.budget_exhausted {
        // The document before could not be worked out within the commit's own budget: that is the commit's budget spent.
        ev.ctx.stats.memory_exhausted |= was.ctx.stats.memory_exhausted;
        ev.ctx.stats.budget_exhausted = true;
        return false;
    }
    !same_result(ev.doc, &then, now)
}

/// Whether `sheet` is the same sheet in the document now and in the one before: for a shape, one there at its place with the same `ID`, master, master
/// shape and `Del`; for any other sheet, one there.
fn same_sheet(now: &Document, then: &Document, sheet: &SheetRef) -> bool {
    match sheet {
        SheetRef::Shape(at) => match (now.shape(at), then.shape(at)) {
            (Some(a), Some(b)) => a.id == b.id && a.master == b.master && a.master_shape == b.master_shape && a.del == b.del,
            _ => false,
        },
        other => then.sheet_of(other).is_some(),
    }
}

/// Whether two workings-out of a cell are the same result: of one kind, found or not alike, and equal or agreeing as a commit tells a result from a saved
/// value ([`crate::compare::agrees`]).
fn same_result(doc: &Document, then: &CellEval, now: &CellEval) -> bool {
    then.kind == now.kind && then.found == now.found && (then.raw == now.raw || crate::compare::agrees(doc, &then.raw, &now.raw))
}

/// An inherited result is written only when it differs from the source's saved value.
fn plan_write_inherited(ev: &mut Evaluator<'_, '_>, doc: &Document, outcome: &CellEval, master: &SheetRef, addr: &CellAddr) -> Plan {
    if !matches!(outcome.kind, CellKind::Formula) || outcome.default_formula || outcome.unsupported.is_some() || outcome.depth_limit_hits > 0 {
        return Plan::Skip;
    }
    let value = match &outcome.raw {
        Value::Error(_) | Value::Unsupported(_) => return Plan::Skip,
        v => v,
    };
    let Some(enc) = encode(value) else { return Plan::Skip };
    // The source's saved value, as typed: the master's own cell.
    let held = ev.res.resolve(master, addr).and_then(|r| {
        let c = r.value.cell?;
        Some((c.value.clone()?, c.unit.clone()))
    });
    // The master's saved value is decoded once for each instance that inherits the cell: its length is charged first.
    if let Some((v, _)) = &held
        && !ev.work(v.text().len())
    {
        return Plan::Skip;
    }
    let source = held.map(|(v, unit)| (decode(v.text(), unit.as_deref(), None), unit));
    if let Some((saved, _)) = &source
        && (matches!(saved, Value::Unsupported(_)) || crate::compare::agrees(doc, saved, value))
    {
        return Plan::Same;
    }
    let unit = unit_to_write(enc.u.as_deref(), outcome.typed);
    Plan::Write(CellEdit::Cached { value: DocValue::from_text(&enc.v), error: None, unit })
}

/// Makes the writes in chunks; a chunk the model refuses is made again one write at a time.
pub(crate) fn apply(doc: &mut Document, pending: Vec<Pending>, report: &mut CommitReport) {
    let mut iter = pending.into_iter().peekable();
    while iter.peek().is_some() {
        let chunk: Vec<Pending> = iter.by_ref().take(CHUNK).collect();
        let batch: Vec<(SheetRef, CellWrite)> = chunk.iter().map(|p| (p.sheet.clone(), p.write.clone())).collect();
        match doc.write_batch(batch) {
            Ok(_) => report.written += chunk.len() as u64,
            Err(_) => {
                for p in chunk {
                    match doc.write_cell(&p.sheet, &p.write.addr, p.write.edit, p.write.origin) {
                        Ok(_) => report.written += 1,
                        Err(_) => {
                            report.refused += 1;
                            if p.added {
                                report.added = report.added.saturating_sub(1);
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---- a write through a formula ---------------------------------------------------------------------------------------

/// Sets a cell to a value as a write from the drawing window or a program does, with the formulas of surviving: a cell
/// whose formula is `BOUND(...)` keeps it and takes `value` as its first argument; one whose formula is `SETATREF(target...)` keeps
/// it and `value` goes to the cell it names, following up to `MAX_SETATREF_CHAIN` such calls. Any other cell is written as the
/// model writes it, by `origin`. The formula of the cell with `BOUND` is rewritten in place: only the bytes of its first argument change, and
/// its saved value is left for the next recalculation.
pub fn write_value(doc: &mut Document, sheet: &SheetRef, addr: &CellAddr, value: &Quantity, origin: WriteOrigin) -> Result<WriteOutcome, DocError> {
    let mut sheet = sheet.clone();
    let mut addr = addr.clone();
    for _ in 0..MAX_SETATREF_CHAIN {
        let step = {
            let mut ctx = EvalCtx::default();
            let mut ev = Evaluator::new(doc, &mut ctx);
            redirect(&mut ev, &sheet, &addr)
        };
        match step {
            Redirect::Bound(formula, unit) => {
                let rewritten = match formula.ast.as_ref() {
                    Ok(Expr::Call(call)) => rewrite_bound(&formula.source, call, value, unit),
                    _ => None,
                };
                let Some(rewritten) = rewritten else {
                    return Err(DocError::Limit { what: "formula text", max: diacraft_formula::MAX_SOURCE_BYTES });
                };
                return doc.write_cell(&sheet, &addr, CellEdit::Formula { formula: Arc::new(rewritten), value: None }, origin);
            }
            Redirect::Target(next_sheet, next_addr) => {
                sheet = next_sheet;
                addr = next_addr;
            }
            Redirect::Plain => break,
        }
    }
    doc.write_cell(&sheet, &addr, CellEdit::Value(DocValue::from_text(&number_text(value.stored))), origin)
}

fn redirect(ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, addr: &CellAddr) -> Redirect {
    let Some(res) = ev.res.resolve(sheet, addr) else { return Redirect::Plain };
    let Some(cell) = res.formula.cell else { return Redirect::Plain };
    let FormulaSlot::Local(formula) = &cell.formula else { return Redirect::Plain };
    let Ok(Expr::Call(call)) = &formula.ast else { return Redirect::Plain };
    if call.is("BOUND") && call.qualifiers.is_empty() && call.args.len() >= 5 {
        let unit = cell.unit.as_deref().and_then(parse_unit).unwrap_or(Unit::DrawingDefault);
        return Redirect::Bound(Arc::clone(formula), unit);
    }
    if call.is("SETATREF")
        && call.qualifiers.is_empty()
        && let Some(Some(Expr::Ref(target))) = call.args.first()
    {
        let env = crate::eval::Env::new(res.on.clone(), res.rebind.clone());
        if let Ok((s, a)) = ev.locate(target, &env) {
            return Redirect::Target(s, a);
        }
    }
    Redirect::Plain
}

/// The number a write gives as the first argument of a `BOUND` call, in the unit its cell shows.
fn written_number(value: &Quantity, unit: Unit) -> Number {
    match unit {
        Unit::DegreesMinutesSeconds => degrees_minutes_seconds_number(value.value_in(unit).unwrap_or(value.stored)),
        Unit::FeetInches => {
            let (feet, inches) = compound_parts(value.value_in(unit).unwrap_or(value.stored), 12.0);
            Number::FeetInches { feet, inches }
        }
        Unit::CiceroDidot => {
            let (ciceros, didots) = compound_parts(value.value_in(unit).unwrap_or(value.stored), 12.0);
            Number::CiceroDidot { ciceros, didots }
        }
        Unit::PicaPoints => {
            let (picas, points) = compound_parts(value.value_in(unit).unwrap_or(value.stored), 12.0);
            Number::PicaPoints { picas, points }
        }
        _ if unit.measure() == diacraft_units::Measure::None || matches!(unit, Unit::DrawingDefault | Unit::Unitless) => {
            Number::with_unit(value.stored, Unit::DrawingDefault)
        }
        _ => Number::with_unit(value.value_in(unit).unwrap_or(value.stored), unit),
    }
}

/// A compound value in its smaller unit as whole first units and what is left, rounded and carried at the boundary as degrees, minutes and seconds are.
fn compound_parts(total: f64, per_first: f64) -> (f64, f64) {
    let sign = if total.is_sign_negative() { -1.0 } else { 1.0 };
    let scaled = total.abs() / per_first;
    let mut whole = scaled.trunc();
    let mut rest = (scaled - whole) * per_first;
    if (rest - rest.round()).abs() <= 1e-9 {
        rest = rest.round();
    }
    if rest >= per_first {
        rest = 0.0;
        whole += 1.0;
    }
    (sign * whole, rest)
}

/// The text of the first argument a write gives a `BOUND` call, in the unit its cell shows.
fn written_argument(value: &Quantity, unit: Unit) -> String {
    diacraft_formula::print(&Expr::Number(written_number(value, unit)))
}

/// A number of degrees as the degrees, minutes and seconds literal of a cell whose unit is degrees-minutes-seconds.
fn degrees_minutes_seconds_number(degrees: f64) -> Number {
    let sign = if degrees.is_sign_negative() { -1.0 } else { 1.0 };
    let magnitude = degrees.abs();
    let mut whole = magnitude.trunc();
    let minute_units = (magnitude - whole) * 60.0;
    let mut minutes = minute_units.trunc();
    let mut seconds = (minute_units - minutes) * 60.0;
    if (seconds - seconds.round()).abs() <= 1e-9 {
        seconds = seconds.round();
    }
    if seconds >= 60.0 {
        seconds = 0.0;
        minutes += 1.0;
    }
    if minutes >= 60.0 {
        minutes = 0.0;
        whole += 1.0;
    }
    Number::DegreesMinutesSeconds { degrees: sign * whole, minutes, seconds }
}

/// The `BOUND` formula with only the bytes of its first argument replaced, or when that cannot be done, the call printed with its
/// first argument replaced. `None` only when the printed formula is longer than the source limit.
fn rewrite_bound(source: &str, call: &Call, value: &Quantity, unit: Unit) -> Option<diacraft_formula::Formula> {
    rewrite_bound_in_place(source, call, value, unit).or_else(|| printed_bound(call, value, unit))
}

/// The `BOUND` formula with only the bytes of its first argument replaced, when the text reads back as the same call and arguments.
fn rewrite_bound_in_place(source: &str, call: &Call, value: &Quantity, unit: Unit) -> Option<diacraft_formula::Formula> {
    let (start, end) = first_argument_span(source)?;
    let argument = written_argument(value, unit);
    let kept = source.len().checked_sub(end.checked_sub(start)?)?;
    let length = kept.checked_add(argument.len())?;
    if length > diacraft_formula::MAX_SOURCE_BYTES {
        return None;
    }
    let mut text = String::with_capacity(length);
    text.push_str(source.get(..start)?);
    text.push_str(&argument);
    text.push_str(source.get(end..)?);
    let formula = diacraft_formula::parse(&text);
    let Some(Expr::Call(rewritten)) = formula.ast.as_ref().ok() else { return None };
    if rewritten.qualifiers != call.qualifiers
        || rewritten.name != call.name
        || rewritten.args.len() != call.args.len()
        || !matches!(rewritten.args.first(), Some(Some(_)))
        || rewritten.args.get(1..) != call.args.get(1..)
    {
        return None;
    }
    Some(formula)
}

/// The call with its first argument replaced in the tree and printed, as a formula of its own: the way a write worked before the
/// text was changed in place. `None` when the printed text is longer than the source limit.
fn printed_bound(call: &Call, value: &Quantity, unit: Unit) -> Option<diacraft_formula::Formula> {
    let mut call = call.clone();
    *call.args.first_mut()? = Some(Expr::Number(written_number(value, unit)));
    let printed = diacraft_formula::print(&Expr::Call(Box::new(call)));
    if printed.len() > diacraft_formula::MAX_SOURCE_BYTES {
        return None;
    }
    Some(diacraft_formula::parse(&printed))
}

/// Where the first argument of the opening `BOUND` call sits in `source`, without the white space around it.
fn first_argument_span(source: &str) -> Option<(usize, usize)> {
    let bytes = source.as_bytes();
    let mut at = skip_space(source, 0)?;
    if bytes.get(at) == Some(&b'=') {
        at = skip_space(source, at + 1)?;
    }
    if !source.get(at..)?.get(..5)?.eq_ignore_ascii_case("BOUND") {
        return None;
    }
    let open = skip_space(source, at + 5)?;
    if bytes.get(open) != Some(&b'(') {
        return None;
    }
    let end = first_argument_end(source, open + 1)?;
    let content = source.get(open + 1..end)?;
    if content.trim().is_empty() {
        return Some((end, end));
    }
    let lead = content.len() - content.trim_start().len();
    let trail = content.len() - content.trim_end().len();
    Some((open + 1 + lead, end - trail))
}

/// `from` moved past the white space after it.
fn skip_space(source: &str, from: usize) -> Option<usize> {
    let rest = source.get(from..)?;
    Some(from + rest.len() - rest.trim_start().len())
}

/// Where the first argument starting at `from` ends: at the comma or closing bracket outside strings, quoted names, brackets and nested brackets.
fn first_argument_end(source: &str, mut at: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut bracket: Option<Bracket> = None;
    while at < bytes.len() {
        if let Some(state) = bracket {
            let (next, closed) = advance_bracket(source, &mut at, state)?;
            bracket = if closed { None } else { Some(next) };
            continue;
        }
        match *bytes.get(at)? {
            b'"' if ends_degrees_literal(bytes, at) => at = at.checked_add(1)?,
            b'\'' if ends_degrees_literal(bytes, at) => at = at.checked_add(1)?,
            b'"' => at = after_quoted(bytes, at + 1, b'"')?,
            b'\'' => at = after_quoted(bytes, at + 1, b'\'')?,
            b'[' => {
                bracket = Some(Bracket::Start);
                at += 1;
            }
            b'(' => {
                depth = depth.checked_add(1)?;
                at += 1;
            }
            b')' if depth == 0 => return Some(at),
            b')' => {
                depth -= 1;
                at += 1;
            }
            b',' if depth == 0 => return Some(at),
            _ => at += 1,
        }
    }
    None
}

/// One step inside a `[...]` index: its name may be in quotes, and after it only white space and `]` stand.
fn advance_bracket(source: &str, at: &mut usize, state: Bracket) -> Option<(Bracket, bool)> {
    let bytes = source.as_bytes();
    let b = *bytes.get(*at)?;
    match state {
        Bracket::Start => {
            let ch = source.get(*at..)?.chars().next()?;
            if ch.is_whitespace() {
                *at += ch.len_utf8();
                Some((Bracket::Start, false))
            } else if b == b'\'' {
                *at += 1;
                Some((Bracket::Quoted, false))
            } else {
                Some((Bracket::Raw, false))
            }
        }
        Bracket::Raw => {
            *at += 1;
            Some((Bracket::Raw, b == b']'))
        }
        Bracket::Quoted => {
            if b == b'\'' {
                if bytes.get(*at + 1) == Some(&b'\'') {
                    *at = at.checked_add(2)?;
                    Some((Bracket::Quoted, false))
                } else {
                    *at = at.checked_add(1)?;
                    Some((Bracket::AfterQuoted, false))
                }
            } else {
                *at = at.checked_add(1)?;
                Some((Bracket::Quoted, false))
            }
        }
        Bracket::AfterQuoted => {
            let ch = source.get(*at..)?.chars().next()?;
            if ch.is_whitespace() {
                *at += ch.len_utf8();
                Some((Bracket::AfterQuoted, false))
            } else if b == b']' {
                *at = at.checked_add(1)?;
                Some((Bracket::AfterQuoted, true))
            } else {
                None
            }
        }
    }
}

/// `at` moved past a string or quoted name that ends with `quote`, whose pairs are two `quote`s.
fn after_quoted(bytes: &[u8], mut at: usize, quote: u8) -> Option<usize> {
    loop {
        let b = *bytes.get(at)?;
        if b == quote {
            if bytes.get(at + 1) == Some(&quote) {
                at = at.checked_add(2)?;
            } else {
                return at.checked_add(1);
            }
        } else {
            at = at.checked_add(1)?;
        }
    }
}
