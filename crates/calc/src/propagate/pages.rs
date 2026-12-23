//! The cells of other pages that read an edit.
//!
//! The graph of the readers of a page's cells ([`crate::ReaderIndex`], `index.rs`) is made for the page an edit is on, and a graph of every page is not
//! affordable. So [`PageLinks`] keeps, for each page, the sheets that hold a formula that names a page and which page names they use ([`Designator`]), and
//! resolves nothing: what a reference reaches is decided when it is asked. It also lists the sheets no page holds, the formulas an instance inherits, and the
//! formulas that read at run time or read the list of pages, so that no formula that can read a page is left out. [`commit_changed_across`] works out the
//! readers on other pages in the commit of the change.
//!
//! `docs/recalculation.md`, "Readers on other pages", gives the whole listing, how it is kept up to date and what is not followed.

mod cross_map;
mod designator;
mod gather;
mod gathered;
mod inherits;
mod link_global;
mod link_page;
mod list_reads;
mod named;
mod page_links;
mod page_names;
mod part;
mod style_reach;
mod target;
mod unpaged;

pub use page_names::PageNames;

pub(crate) use cross_map::CrossMap;
pub(crate) use designator::Designator;
use gather::Gather;
pub(crate) use gathered::Gathered;
use inherits::Inherits;
use link_global::LinkGlobal;
use link_page::LinkPage;
use list_reads::ListReads;
pub(crate) use named::Named;
pub(crate) use page_links::PageLinks;
use part::Part;
pub(crate) use style_reach::StyleReach;
pub(crate) use target::Target;
pub(crate) use unpaged::Unpaged;

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, ShapeRef, Sheet, SheetRef, Source};
use diacraft_formula::{Call, Expr, Formula, Qualifier};

use crate::eval::references::parts::PartNames;
use crate::eval::{Budget, EvalCtx, EvalOptions, EvalStats, Evaluator};
use crate::propagate::affected::{Reader, page_of};
use crate::propagate::changes::{Changes, SectionFormulas, each_formula};
use crate::propagate::commit::{CommitReport, commit_changed_within};
use crate::propagate::commit_memory::CommitMemory;
use crate::propagate::index::ReaderIndex;
use crate::rules;

/// The calls that work a text out as a formula, whose reads are decided when they run.
const RUN_TIME_FUNCTIONS: [&str; 2] = ["EVALTEXT", "EVALCELL"];

/// What the formula one call or reference is part of says, from the qualifiers before it and the name of the call.
struct Reading {
    names: Vec<Designator>,
    wild: bool,
    list: ListReads,
    unpaged: Unpaged,
}

/// One sheet of the listing: what it reads of the pages, and what the entry was charged.
#[derive(Debug)]
struct Entry {
    sheet: SheetRef,
    named: Named,
    bytes: u64,
}

/// What putting a page's listing right came to.
enum Update {
    /// The sheets that name a page are the ones they were.
    Same,
    /// A sheet's formulas changed and the list was made again for it.
    Changed,
    /// The page is to be made again whole.
    Remake,
}

type MasterShapes = Inherits;

impl Evaluator<'_, '_> {
    /// The styles that can give a sheet a formula that is looked at: found when first asked, for this evaluator.
    pub(crate) fn style_reach(&mut self) -> Rc<StyleReach> {
        if let Some(known) = &self.style_reach {
            return Rc::clone(known);
        }
        let made = Rc::new(StyleReach::of(self));
        self.style_reach = Some(Rc::clone(&made));
        made
    }
}

/// Adds the pages the qualifiers name, each once (`known` says which are in `out`: a formula may name thousands, and a search of the list for each would be quadratic), and the arguments of the
/// calls among them to `stack`.
fn note_qualifiers<'a>(qualifiers: &'a [Qualifier], stack: &mut Vec<&'a Expr>, out: &mut Reading, known: &mut HashSet<Designator>) {
    for q in qualifiers {
        match q {
            Qualifier::Path(segments) => {
                if let [one] = segments.as_slice() {
                    if one.name.eq_ignore_ascii_case("Pages")
                        && let Some(index) = &one.index
                    {
                        let named = Designator::of(index);
                        if known.insert(named.clone()) {
                            out.names.push(named);
                        }
                    } else if one.index.is_none() && one.name.eq_ignore_ascii_case("TheDoc") {
                        out.unpaged.doc = true;
                    } else if one.index.is_none() && one.name.eq_ignore_ascii_case("Styles") {
                        out.unpaged.styles = true;
                    } else if one.index.is_some() && one.name.eq_ignore_ascii_case("Masters") {
                        out.unpaged.masters = true;
                    }
                }
            }
            Qualifier::Call { args, .. } => stack.extend(args.iter().flatten()),
        }
    }
}

/// What a call says by its name.
fn note_call(call: &Call, out: &mut Reading) {
    out.wild |= RUN_TIME_FUNCTIONS.iter().any(|f| call.is(f));
    out.list = out.list.or(ListReads::of(call));
}

/// What a formula reads of the pages: every `Pages[..]` before a reference or a call, anywhere in the tree, and the calls that read at run time or the list of pages. Walked with a stack of
/// its own, so a tree of any depth is walked.
pub(crate) fn read_by(expr: &Expr) -> Named {
    let mut out = Reading { names: Vec::new(), wild: false, list: ListReads::default(), unpaged: Unpaged::default() };
    let mut known: HashSet<Designator> = HashSet::new();
    let mut stack: Vec<&Expr> = vec![expr];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => note_qualifiers(&r.qualifiers, &mut stack, &mut out, &mut known),
            Expr::Call(c) => {
                note_qualifiers(&c.qualifiers, &mut stack, &mut out, &mut known);
                note_call(c, &mut out);
                stack.extend(c.args.iter().flatten());
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    Named { names: out.names.into(), wild: out.wild, list: out.list, unpaged: out.unpaged }
}

/// Whether the text of a formula can say what the listing looks for, which a scan of its bytes tells without the tree: an index cannot be written without a `[`, the calls it looks for hold
/// `EVAL` or `PAGEN` or `PAGEC`, and the sheets no page holds are named by `TheDoc` or `Styles`, in any letter case, **when `look` says they are worth listing** (a text that names only
/// `TheDoc` is not looked at, and costs nothing, in a drawing whose document sheet reads nothing beyond itself: [`Inherits`]).
pub(crate) fn worth_a_look(source: &str, look: Unpaged) -> bool {
    let bytes = source.as_bytes();
    bytes.contains(&b'[')
        || bytes.windows(4).any(|w| w.eq_ignore_ascii_case(b"eval"))
        || bytes
            .windows(5)
            .any(|w| w.get(..4).is_some_and(|f| f.eq_ignore_ascii_case(b"page")) && matches!(w.get(4), Some(b'n' | b'N' | b'c' | b'C')))
        || ((look.doc || look.styles)
            && bytes.windows(6).any(|w| (look.doc && w.eq_ignore_ascii_case(b"thedoc")) || (look.styles && w.eq_ignore_ascii_case(b"styles"))))
}

/// The formulas `sheet` gets from a style for the cells `inherited` (which it holds as `Inh`): each is resolved, a step for each, and kept when the chain finds a formula of its own on a style
/// (a formula found on a master shape is the instance's through the master shape, which has its own rule).
pub(crate) fn style_formulas(ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, inherited: &[CellAddr]) -> Vec<(CellAddr, Arc<Formula>)> {
    let mut out: Vec<(CellAddr, Arc<Formula>)> = Vec::new();
    for addr in inherited {
        if !ev.steps(1) {
            break;
        }
        let Some(found) = ev.res.resolve(sheet, addr) else { continue };
        if !matches!(found.formula.source, Source::Style { .. }) {
            continue;
        }
        if let Some(cell) = found.formula.cell
            && let FormulaSlot::Local(formula) = &cell.formula
        {
            out.push((addr.clone(), Arc::clone(formula)));
        }
    }
    out
}

/// What one formula reads of the pages: nothing for nearly every formula, whose text is looked at for a `[` or a call's name and no more; a formula that may matter is walked, a step a node.
fn scan_formula(ev: &mut Evaluator<'_, '_>, formula: &Formula, look: Unpaged) -> Named {
    if ev.ctx.stats.budget_exhausted || !worth_a_look(&formula.source, look) {
        return Named::default();
    }
    let Ok(expr) = &formula.ast else { return Named::default() };
    if !ev.steps(expr.node_count()) {
        return Named::default();
    }
    read_by(expr)
}

/// The formulas a sheet gets from a style for the cells it holds as `Inh`, with their cells: none, and no look at the sheet's cells, unless a link of the sheet names a style that holds
/// a formula that is looked at ([`StyleReach::gives`]).
pub(crate) fn style_given(ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, data: &Sheet, memo: &mut SectionFormulas) -> Vec<(CellAddr, Arc<Formula>)> {
    let reach = ev.style_reach();
    if reach.is_empty() || !reach.gives(ev, sheet, data) {
        return Vec::new();
    }
    let mut inherited: Vec<CellAddr> = Vec::new();
    each_formula(data, memo, |addr, formula| {
        if formula.is_none() {
            inherited.push(addr.clone());
        }
    });
    style_formulas(ev, sheet, &inherited)
}

/// What the formulas a sheet holds, and those it gets from a style, read of the pages, each once: nothing for nearly every sheet. **A step for each 64 bytes of formula text a sheet holds**, and a
/// formula that may matter is walked for what it reads, a step a node.
fn scan_sheet(ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, data: &Sheet, memo: &mut SectionFormulas, look: Unpaged) -> Named {
    let mut gathered = Gather::default();
    let mut text_bytes = 0_usize;
    each_formula(data, memo, |_, formula| {
        let Some(formula) = formula else { return };
        text_bytes = text_bytes.saturating_add(formula.source.len());
        gathered.add(&scan_formula(ev, formula, look));
    });
    for (_, formula) in style_given(ev, sheet, data, memo) {
        text_bytes = text_bytes.saturating_add(formula.source.len());
        gathered.add(&scan_formula(ev, &formula, look));
    }
    // A budget this spends is read by the caller from the evaluator (`stats.budget_exhausted`), as for every walk of the page.
    let _ = ev.steps(text_bytes.div_ceil(rules::UNITS_PER_STEP));
    gathered.done()
}

/// What an instance of a master shape inherits of the pages: what that shape names (nothing when no master shape names a page, which is looked up first, so that a drawing in which none does
/// asks no instance for its master).
fn inherited(ev: &mut Evaluator<'_, '_>, at: &ShapeRef, masters: &MasterShapes) -> Option<Named> {
    if masters.is_empty() || !ev.steps(1) {
        return None;
    }
    let Ok(Some(step)) = ev.res.master_step(at) else { return None };
    masters.get(&SheetRef::Shape(step.shape)).cloned()
}

/// The entry of a sheet of a page: what its formulas name, with what its master shape names if it is an instance.
fn entry_of(ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, data: &Sheet, memo: &mut SectionFormulas, masters: &MasterShapes) -> Option<Entry> {
    let own = scan_sheet(ev, sheet, data, memo, masters.gates.unwrap_or(Unpaged::ALL));
    // **An instance is listed under every name it inherits**, one place each in the index of names ([`PageLinks::rebuild`]), so it is charged for each of them, as a sheet that names them itself is:
    // a master shape that names 200 pages and 500 instances of it are 100,000 places, and are charged as 100,000 (the names themselves are shared, the places are not).
    let named = match sheet {
        SheetRef::Shape(at) => match inherited(ev, at, masters) {
            Some(from_master) if own.is_empty() => from_master,
            Some(from_master) => own.with(&from_master),
            None => own,
        },
        _ => own,
    };
    let named = match masters.gates {
        Some(gates) => named.masked(gates),
        None => named,
    };
    if named.is_empty() {
        return None;
    }
    let bytes = named.bytes();
    Some(Entry { sheet: sheet.clone(), named, bytes })
}

/// Whether any sheet of the document names a master (`Masters[..]!`): brings the listing of the sheets that name a page to the state of `doc` and says whether a sheet of any page, or of the sheets no
/// page holds, reads a master. A call that wrote a cell of a master's shape asks it before it works the cells that read it out: **no page's graph is made and no cell worked out for the answer**, only
/// the listing, which the next commit finds kept. → the answer, `true` when the budget or the memory ran out (so that the commit that follows is made and refuses in words), and the steps
/// it took.
pub fn masters_are_named(index: &mut ReaderIndex, doc: &Document, budget: &Budget, options: EvalOptions) -> (bool, u64) {
    let mut ctx = EvalCtx::new(options, *budget);
    let named = {
        let mut ev = Evaluator::new(doc, &mut ctx);
        index.sync_links(&mut ev, doc);
        !index.links.of_masters.is_empty()
    };
    crate::work::stepped(ctx.stats.steps);
    (named || ctx.stats.budget_exhausted || ctx.stats.memory_exhausted, ctx.stats.steps)
}

/// [`crate::commit_changed_with`] for an edit that may be read by cells of other pages: **what [`crate::commit_changed_with`] gives for a change of cells, which already goes after the cells of other pages
/// that name them** (`affected.rs`, in the one commit), and, for a pass over the whole of a page (a style, a master or the document's sheet changed, and every cell of the page was worked
/// out: [`Changes::whole_page`]), **one more commit** for the cells of other pages that name the page and what reads them in turn, within what the first left of the budget. A cell that comes
/// out as it was passes nothing on, so a page that was worked out in the same call costs what it takes to find it is right, and a call that works every page out whole says so
/// ([`Changes::other_pages_worked`]) and has no commit added. The report takes what the second commit did.
///
/// **A change to the pages themselves** ([`Changes::page_names`]) is turned into the cells that name them first (`PageLinks::readers_naming`, in the budget of the call), and they are worked out
/// in the same commit as the rest of the change: `page` is then the page of the first of them, so that the graph made for the commit is of a page that is read. **So is a change to the names of the
/// masters and styles** ([`Changes::part_names`]), whose readers a walk of the drawing finds (`parts.rs`).
pub fn commit_changed_across(
    index: &mut ReaderIndex,
    doc: &mut Document,
    budget: &Budget,
    options: EvalOptions,
    page: u32,
    changes: &Changes,
) -> CommitReport {
    let mut probe = EvalStats::default();
    let mut named: Option<Changes> = None;
    let mut page = page;
    if !changes.page_names.is_empty() || !changes.part_names.is_empty() {
        let (stats, named_changes, first_page) = named_changes(index, &*doc, budget, &options, page, changes);
        probe = stats;
        if probe.budget_exhausted || probe.memory_exhausted {
            return CommitReport {
                budget_exhausted: probe.budget_exhausted,
                memory_exhausted: probe.memory_exhausted,
                stats: probe,
                ..CommitReport::default()
            };
        }
        let Some(more) = named_changes else {
            return CommitReport { stats: probe, ..CommitReport::default() };
        };
        named = Some(more);
        page = first_page;
    }
    let changes = named.as_ref().unwrap_or(changes);
    let left = Budget { steps: budget.steps.saturating_sub(probe.steps), bytes: budget.bytes };
    // The pass over the page and the one over its readers elsewhere are one commit, and share its memory.
    let mut memory = CommitMemory::new(budget.bytes);
    let mut report = commit_changed_within(&mut memory, index, doc, &left, options.clone(), page, changes);
    report.stats.absorb(&probe);
    if !changes.whole_page || changes.other_pages_worked || report.budget_exhausted || report.memory_exhausted || doc.page(page).is_none() {
        return report;
    }
    let readers = readers_after_whole_page(index, &*doc, budget, &options, page, &mut report);
    if readers.is_empty() || report.budget_exhausted {
        return report;
    }
    let left = Budget { steps: budget.steps.saturating_sub(report.stats.steps), bytes: memory.left() };
    // These are cells that read what the pass changed, and none was written: the shapes that take one from a style or a master's shape are gone after when the commit writes it
    // and not for being on the list.
    let more =
        commit_changed_within(&mut memory, index, doc, &left, options, page, &Changes { cells: readers, heirs_worked: true, ..Changes::default() });
    // Every count of the second commit is added, the `SETF` writes of the calls it reached among them.
    report.absorb(&more);
    report
}

/// The readers of a change to the names of pages, masters or styles, in the changes of one commit.
fn named_changes(
    index: &mut ReaderIndex,
    doc: &Document,
    budget: &Budget,
    options: &EvalOptions,
    page: u32,
    changes: &Changes,
) -> (EvalStats, Option<Changes>, u32) {
    let mut ctx = EvalCtx::new(options.clone(), *budget);
    let readers = {
        let mut ev = Evaluator::new(doc, &mut ctx);
        let mut readers = Vec::new();
        if !changes.page_names.is_empty() {
            index.sync_links_for_pages(&mut ev, doc);
            readers = index.links.readers_naming(&mut ev, &changes.page_names);
        }
        if !changes.part_names.is_empty() {
            readers.extend(crate::eval::references::parts::readers(&mut ev, &changes.part_names));
        }
        readers
    };
    let probe = ctx.stats;
    crate::work::stepped(probe.steps);
    if probe.budget_exhausted || probe.memory_exhausted {
        return (probe, None, page);
    }
    let only_names = !changes.whole_page
        && changes.cells.is_empty()
        && changes.rows.is_empty()
        && changes.sections.is_empty()
        && changes.fresh.is_empty()
        && changes.removed.is_empty()
        && changes.reread.is_empty();
    let mut more = Changes { page_names: PageNames::default(), part_names: PartNames::default(), ..changes.clone() };
    more.reread.extend(readers);
    // Nothing reads what changed: there is nothing to work out, and no graph is made.
    if more.is_empty() {
        return (probe, None, page);
    }
    let page = if only_names && let Some(first) = more.reread.iter().find_map(|(sheet, _)| page_of(sheet)).filter(|first| doc.page(*first).is_some())
    {
        first
    } else {
        page
    };
    (probe, Some(more), page)
}

/// The cells of other pages that read a page after a whole-page pass, in the budget the pass left.
fn readers_after_whole_page(
    index: &mut ReaderIndex,
    doc: &Document,
    budget: &Budget,
    options: &EvalOptions,
    page: u32,
    report: &mut CommitReport,
) -> Vec<Reader> {
    let left = Budget { steps: budget.steps.saturating_sub(report.stats.steps), bytes: budget.bytes };
    let mut ctx = EvalCtx::new(options.clone(), left);
    let readers = {
        let mut ev = Evaluator::new(doc, &mut ctx);
        index.sync_links(&mut ev, doc);
        let sheets = doc.page(page).map(|p| index.links.naming(p)).unwrap_or_default();
        let mut formulas = SectionFormulas::default();
        let mut out = if sheets.is_empty() { Vec::new() } else { CrossMap::make(&mut ev, &sheets, Target::Page(page), &mut formulas).every_reader() };
        // The cells that read at run time are worked out after a pass over a page too.
        let wild = index.links.wild_readers(&mut ev, &mut formulas);
        let known: HashSet<Reader> = out.iter().cloned().collect();
        out.extend(wild.into_iter().filter(|reader| !known.contains(reader)));
        out
    };
    report.stats.absorb(&ctx.stats);
    report.budget_exhausted |= ctx.stats.budget_exhausted;
    report.memory_exhausted |= ctx.stats.memory_exhausted;
    readers
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/calc/src/propagate/pages/tests.rs"]
mod tests;
