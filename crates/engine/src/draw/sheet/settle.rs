//! After an edit: recalculate what it changed through `calc`, then route again the connectors it moved.

mod call_scope;
mod edit_routes;
mod lanes;
mod route_phases;

pub(crate) use call_scope::CallScope;
pub(crate) use edit_routes::EditRoutes;

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_calc::{Budget, Changes, PageNames, PartNames};
use diacraft_doc::{CellAddr, Document, Lookup, Owner, Resolver, SectionKey, ShapeRef, SheetRef, Value};
use diacraft_route::Work;

use crate::calc_index::{changes_between, commit_changed};

use crate::draw::connectors::Planned;
use crate::draw::label;
use crate::draw::obstacle_detour::Lanes;
use crate::draw::read::Reader;
use crate::draw::refit::{Left, MAX_LEFT_LISTED};
use crate::draw::scan::Located;
use crate::draw::shapes::subtree_ids;
use crate::draw::sheet::{changed_pages, comparison_base, moves_shape};
use crate::draw::{Problem, require_page};

/// How far two numbers of a cell may be and still be the same value: a recalculation gives a size its last digits again.
const SAME_VALUE: f64 = 1.0e-9;

/// **The most connectors one edit tries to route again**, outside the refit of a group, which has its own ([`crate::draw::MAX_REROUTED`]): 10,000, in all, however
/// many times the edit routes (a move, a resize, a new connector, the Connectors menu), whatever the pages. A try costs the same whatever comes of it (a route that comes back as
/// none, the test of a fixed route for a crossing), so it is the tries that are counted. Past the most the ends are where the recalculation put them (they follow the shapes
/// they are glued to), the route is the one the connector had, and **the command's answer says the connector** (`groups_left`, `kind` `connector`, as a refit says the
/// connectors it left). The specifications say nothing of what the reference application does with very many connectors, so the number is ours: a routing costs a few
/// microseconds once the glue, the shapes and their points are read once for the edit (`crate::draw::reroute::EndIndex`), and 10,000 of them are less than the recalculation of their
/// ends costs (the measures are in `integration-tests/crates/engine/it/draw/connect/connectors/connect_cost.rs`). A call that no session makes (a library caller's) has the number for each call.
pub const MAX_ROUTED_PER_EDIT: usize = 10_000;

/// **The most commits of reached pages one inside another**: the routing of the pages a commit reached may place a glued end or refresh a field, which is a commit that reaches
/// pages in its turn. A chain of pages that change one another through more than this many commits, one after the other, is refused in words with nothing changed, as a budget that runs out is.
const MAX_REACH_DEPTH: u32 = 8;

thread_local! {
    /// How many routings of reached pages are running one inside another on this thread.
    static REACH_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// The shapes whose fields the pages an edit reaches may still have refreshed, **in all, whatever the number of commits one inside another** (the edit's own refresh looks at
    /// [`crate::draw::fields::MAX_AUTO_SHAPES`]): set when an edit begins ([`EditRoutes::enter`]) or, for a call outside an edit, when the outermost routing of reached pages does.
    static FIELD_SHAPES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

thread_local! {
    /// How many calls that settle an edit are running one inside another on this thread ([`CallScope`]).
    static CALL_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// The routing work left to the edit, for every way past other shapes of every call of it.
    static OBSTACLE_STEPS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// The lanes a layout kept for the connectors of a page, while it routes them ([`with_lanes`]).
    static LANES: std::cell::RefCell<Option<(u32, std::rc::Rc<Lanes>)>> = const { std::cell::RefCell::new(None) };
}

/// **The routing work of one edit**: every put right of the page's scene and every search for a way past other shapes of every call of the edit, in steps of `diacraft_route::Work`.
/// The routes after it get the first try, and the answer says them. One search also has the router's own cap.
const MAX_WORK_PER_EDIT: u64 = 50_000_000;

thread_local! {
    static EDIT: std::cell::RefCell<Option<EditRouting>> = const { std::cell::RefCell::new(None) };
}

/// For as long as it lives, one more routing of reached pages is running: `None` when that is more than [`MAX_REACH_DEPTH`].
struct ReachDepth;

/// What the routings of one edit share: the tries left of [`MAX_ROUTED_PER_EDIT`], and the connectors left past them, the first [`MAX_LEFT_LISTED`] said and the others counted.
struct EditRouting {
    tries: usize,
    left: Vec<Left>,
    unlisted: usize,
}

/// What a routing may spend: the evaluator's steps left (taken off as they are used), the most connectors it routes, and whether a budget that runs out in placing
/// an end is a refusal.
pub(in crate::draw) struct Routing<'a> {
    pub steps: &'a mut u64,
    pub limit: usize,
    pub strict: bool,
    /// Where the own label of a connector is to sit along its new route, by the connector's `ID`: an import's (`route_imported`). A connector with no entry has its label put on the
    /// middle leg of its route, as every connector DiaCraft routes does.
    pub anchors: Option<&'a HashMap<u32, label::Anchored>>,
    /// Connectors whose legs are followed from `before` to the ends they have now, whatever else the call moved ([`follow_imported`]).
    pub follow: &'a [u32],
}

/// What [`route_after_within`] did: the connectors the edit moved that it did not route again because `limit` was reached (a refit of a group says them),
/// and how many connectors it **tried** to route, whatever came of the try: the work is the attempts, and a connector whose route comes back as none costs what one
/// that is routed costs. A fixed route set to reroute as needed or on crossover is tried by the test of whether a leg of it crosses a shape it is glued to
/// And a test that finds none is a try all the same.
pub(in crate::draw) struct Rerouted {
    pub left: Vec<u32>,
    pub attempted: usize,
    /// How many of the connectors tried came back with a route that was written.
    pub routed: usize,
    /// The connectors routed without going round other shapes, since the edit's routing work ran out.
    pub not_around: Vec<u32>,
}

/// What the routing of an import did on a page: the connectors tried, and how many of them were given a route.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Imported {
    pub attempted: usize,
    pub routed: usize,
}

impl ReachDepth {
    fn enter() -> Option<ReachDepth> {
        let depth = REACH_DEPTH.with(std::cell::Cell::get);
        if depth >= MAX_REACH_DEPTH {
            return None;
        }
        REACH_DEPTH.with(|d| d.set(depth.saturating_add(1)));
        Some(ReachDepth)
    }
}

impl Drop for ReachDepth {
    fn drop(&mut self) {
        REACH_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

/// Recalculates what the edit changed on page `page`, so that the saved `V` values are right for the renderer and for the writer, then
/// routes again the connectors the edit moved (`crate::draw::reroute` says which: a connector of ours that follows a shape in `touched` or is named
/// in `touched` or `extra`, and a connector of a file with a glued end that moved, unless its route is fixed). `before` is the document as the
/// command found it, and what differs from it on the page is what the edit changed (`calc::changes_between`).
///
/// **What is recalculated** (`calc::commit_changed`): the cells the edit wrote, and every cell that reads one of them, again and
/// again: through its formula (`Width`, `Sheet.4!PinX`), through a function that carries a point between frames (`PAR(PNT(Sheet.4!Connections.X1,
/// ...))`, which is how a connector follows its shape), through a `Connect` row, or through the master it inherits a formula from, **or through another page** (`Pages[Page-1]!Sheet.10!Width`,
/// the commit goes on to the cells of the pages that name this one, and to what reads those, on whatever page). A cell
/// elsewhere on the page keeps the value the file saved, whatever this evaluator would give for it; a cell that is recalculated is written only
/// where the result differs from what it holds.
///
/// **What it costs.** The cells that read a changed cell are found from the formulas of the page, once for each formula, and the cells
/// worked out are those. `integration-tests/crates/engine/it/draw/shapes/edit_cost.rs` measures one move on a page of 500 shapes and 300 connectors. The writes themselves go
/// through `write_batch` in chunks, one lookup build for each chunk.
pub fn settle(doc: &mut Document, before: &Document, page: u32, touched: &[u32], extra: &[u32]) -> Result<(), Problem> {
    settle_forced(doc, before, page, touched, extra, &[])
}

/// [`settle`] with connectors `forced` to be routed again whatever else holds: a hand edit or a fixed code does not stop them, and nor does an end
/// that did not move (the Connectors menu, Reset Connector).
pub(crate) fn settle_forced(doc: &mut Document, before: &Document, page: u32, touched: &[u32], extra: &[u32], forced: &[u32]) -> Result<(), Problem> {
    crate::tally::draw::settled();
    require_page(doc, page)?;
    // A shape whose pin the edit wrote, and so no longer reads the cells that held it to a guide, is released first (`snap::hold`):
    // the cells the release writes are worked out with the rest of the edit.
    let changes = changes_between(before, doc, page);
    // The shapes a guide the edit moved or turned carries are changed by it as much as the guide is: the connectors glued to them
    // are placed and routed again.
    let mut touched: Vec<u32> = touched.iter().copied().chain(crate::snap::hold::carried_by_guides(doc, page, &changes.cells)).collect();
    let released = crate::snap::hold::release_broken(doc, page, &changes.cells)?;
    // The drawing as the edit's own writes left it: what the recalculation changes from here is the edit's doing and no one names it. **An edit that wrote a master, a
    // style, a theme or the document** (`whole_page`: a change that is no cell of the page) moves the shapes that read it by inheritance as it writes, before any recalculation, so
    // those are compared with the drawing as the command found it.
    let written = (!changes.whole_page).then(|| doc.clone());
    if released {
        recalculate(doc, before, page)?;
    } else {
        commit(doc, page, &changes)?;
    }
    // A field in a shape the edit changed shows what the shape is now.
    crate::draw::fields::refresh_changed(doc, page, &changes.cells);
    // **A shape the recalculation moved or resized is changed by the edit as much as one the edit named**: a theme or a style gives the text another face, a text
    // grows a compartment, a formula reads a size; the connectors glued to those shapes are routed again with the rest.
    touched.extend(recalculated_shapes(written.as_ref().unwrap_or(before), doc, page));
    route_after(doc, before, page, &touched, extra, forced)
}

/// **The shapes of `page` that a recalculation moved or resized**: the shapes that are not connectors and whose pose, size or outline cells
/// hold another value in `doc` than in `was`, the drawing before the recalculation. A command names the shapes it moves (`touched`); a recalculation names none, and the shape a
/// formula or a text measure resized has no one to say so, so what the two documents hold is compared, which costs what the recalculation wrote (`changes_between` skips what is the same
/// allocation) **and nothing on a page that holds no glue**.
///
/// A cell counts only when its value is not the one it held (within [`SAME_VALUE`]): a shape that was given a link to a style, or a formula worked out to the number it had, is listed
/// by the comparison of the two documents and has not moved, and a connector routed again for it would lose the place of its label for no change. **A connector is
/// left out**: it follows the shapes it is glued to by its formulas and is routed because a shape it follows moved, and one the recalculation changed is not a connector
/// the edit is about (`touched` makes a connector a subject, which a route held by `DynamicsOff` or `ConFixedCode` does not stop). The shapes are where `was` has them as `doc` does (a
/// recalculation adds and takes out none); one that is not is listed. A page too large to compare shape by shape gives none: its connectors keep the routes they have.
///
/// **An edit of a master, a style, a theme or the document** (the two drawings differ outside the page's own sheet and shapes, which `changes_between` calls the whole page) moves the
/// shapes that read it by what they inherit, which no cell of the shape records: an instance of a master whose width was written has no cell of its own to hold it. There the shapes
/// that a connector's moved end is glued to are listed too ([`shapes_glued_to_moved_ends`]): a cell of an end follows its shape by a formula and is what the recalculation did to it.
pub(crate) fn recalculated_shapes(was: &Document, doc: &Document, page: u32) -> Vec<u32> {
    if doc.page(page).is_none_or(|p| p.connects.is_empty()) {
        return Vec::new();
    }
    let plain = changes_between(was, doc, page);
    let whole = plain.whole_page;
    let changes = if whole { changes_between(&comparison_base(was, doc), doc, page) } else { plain };
    let mut moved = if changes.whole_page { Vec::new() } else { shapes_with_moved_cells(was, doc, &changes) };
    if whole {
        moved.extend(shapes_glued_to_moved_ends(was, doc, page));
    }
    moved.sort_unstable();
    moved.dedup();
    moved
}

/// The shapes among `changes` (the cells that differ between `was` and `doc`) that are not connectors and hold another value in a cell that moves or reshapes them.
fn shapes_with_moved_cells(was: &Document, doc: &Document, changes: &Changes) -> Vec<u32> {
    let (old, new) = (Resolver::new(was), Resolver::new(doc));
    let reader = Reader::new(doc);
    // The shapes known not to be connectors, and those that need no more cells looked at: connectors, and shapes already listed.
    let mut plain: HashSet<u32> = HashSet::new();
    let mut done: HashSet<u32> = HashSet::new();
    let mut moved: Vec<u32> = Vec::new();
    for (sheet, addr) in changes.cells.iter().filter(|(_, addr)| moves_shape(addr)) {
        let SheetRef::Shape(at) = sheet else { continue };
        let Some(shape) = doc.shape(at).filter(|_| matches!(at.owner, Owner::Page(_))) else { continue };
        if done.contains(&shape.id) {
            continue;
        }
        if !plain.contains(&shape.id) {
            if reader.is_one_d(sheet) {
                done.insert(shape.id);
                continue;
            }
            plain.insert(shape.id);
        }
        let there = was.shape(at).is_some_and(|old_shape| old_shape.id == shape.id);
        if !there || !same_value(was, doc, &old, &new, sheet, addr) {
            done.insert(shape.id);
            moved.push(shape.id);
        }
    }
    moved
}

/// The shapes that a glued end of a connector of `page` has moved from: a connector is looked up in `was` and in `doc` (two walks of the page for all of them, never one for each), and
/// the shape its `Connect` row on an end names is listed when either of the two cells of that end holds another place now (within [`SAME_VALUE`]). A connector that is not in both is
/// left out (a new one is routed by the command that made it).
fn shapes_glued_to_moved_ends(was: &Document, doc: &Document, page: u32) -> Vec<u32> {
    let Some(p) = doc.page(page) else { return Vec::new() };
    let ends = |from: &str| match from {
        "BeginX" | "BeginY" => Some(["BeginX", "BeginY"]),
        "EndX" | "EndY" => Some(["EndX", "EndY"]),
        _ => None,
    };
    let glued: Vec<(u32, [&str; 2], u32)> =
        p.connects.iter().filter_map(|c| Some((c.from_sheet, ends(c.from_cell.as_deref()?)?, c.to_sheet))).collect();
    if glued.is_empty() {
        return Vec::new();
    }
    let wires: HashSet<u32> = glued.iter().map(|(wire, _, _)| *wire).collect();
    let (Ok(new_at), Ok(old_at)) = (crate::draw::scan::find_named(doc, page, &wires), crate::draw::scan::find_named(was, page, &wires)) else {
        return Vec::new();
    };
    let (old, new) = (Reader::new(was), Reader::new(doc));
    let mut moved: Vec<u32> = Vec::new();
    for (wire, cells, to) in glued {
        let (Some(now), Some(then)) = (new_at.get(&wire), old_at.get(&wire)) else { continue };
        let (now, then) = (SheetRef::Shape(now.clone()), SheetRef::Shape(then.clone()));
        if cells.iter().any(|name| (new.number(&now, name) - old.number(&then, name)).abs() > SAME_VALUE) {
            moved.push(to);
        }
    }
    moved
}

/// Whether the cell at `addr` of `sheet` holds the same value in the two documents (numbers within [`SAME_VALUE`], other values as text).
fn same_value(was: &Document, doc: &Document, old: &Resolver<'_>, new: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr) -> bool {
    match (value_in(was, old, sheet, addr), value_in(doc, new, sheet, addr)) {
        (None, None) => true,
        (Some(a), Some(b)) => match (a.number(), b.number()) {
            (Some(x), Some(y)) => (x - y).abs() <= SAME_VALUE,
            _ => a == b,
        },
        _ => false,
    }
}

/// The value the cell at `addr` of `sheet` holds in `doc`: the sheet's own, found by one lookup (a page of thousands of shapes that were each given a link to a style holds its cells as
/// it did, and is compared without a walk up the master and the styles for each), and else what the cell inherits.
fn value_in(doc: &Document, res: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<Value> {
    if let Some(own) = doc.sheet_of(sheet)
        && let Lookup::Found(cell) = own.lookup(addr)
        && let Some(value) = &cell.value
    {
        return Some(value.clone());
    }
    res.resolve(sheet, addr).and_then(|found| found.value.cell.and_then(|cell| cell.value.clone()))
}

/// **After a recalculation that a caller worked out itself** (a theme, a format, a text typed): the connectors glued to the shapes it moved or resized ([`recalculated_shapes`]) are
/// routed again, as they are after a command that moves or resizes the shape. `was` is the drawing before the recalculation.
pub(crate) fn route_recalculated(doc: &mut Document, was: &Document, page: u32) -> Result<(), Problem> {
    let moved = recalculated_shapes(was, doc, page);
    if moved.is_empty() {
        return Ok(());
    }
    route_after(doc, was, page, &moved, &[], &[])
}

/// [`route_recalculated`] for every page that the edit changed (a refresh of the fields of many pages, which works the text of each out and writes it): `was` is the drawing before the
/// edit, and the pages are found by pointer, so a page the edit did not write costs nothing. **The pages share one budget of the evaluator's steps** (`Budget::DEFAULT_STEPS`, the one a
/// page has), as the pages one commit reaches do ([`route_reached_within`]): a drawing of many pages that each cost just under it was routed in as many budgets. Once it is spent the edit is
/// refused, as a recalculation that passes its budget is.
pub(crate) fn route_recalculated_pages(doc: &mut Document, was: &Document) -> Result<(), Problem> {
    let _call = CallScope::enter();
    let pages = changed_pages(was, doc);
    // A budget is handed out only where a page was changed.
    if pages.is_empty() {
        return Ok(());
    }
    let mut steps = Budget::DEFAULT_STEPS;
    note_granted(steps);
    route_recalculated_on_within(doc, was, &pages, &mut steps)
}

/// [`route_recalculated_within`] for each of `pages`, **one after the other within the same `steps`**: each takes its own off what is left, so that the pages together pass what one page
/// may and not what each of them may. **Every commit of the call draws on the same budget** ([`crate::calc_index::SharedSteps`], which holds the commits that are not handed `steps` too). A
/// routing that runs out of steps while it works out what reads its routes is no error of its own, and what it took is spent; a call that has spent them all is refused in the words of a
/// recalculation that passes its budget: at the next page that has a shape to route, or at the end of the last.
pub(crate) fn route_recalculated_on_within(doc: &mut Document, was: &Document, pages: &[u32], steps: &mut u64) -> Result<(), Problem> {
    let _shared = crate::calc_index::SharedSteps::enter(*steps);
    // The cells the readers of the pages work out (an end that holds a formula and no saved value) draw on one budget for the call too, and not the 8 million each reader has.
    let _worked = crate::draw::worked::WorkedBudget::new(crate::draw::worked::WORKED_STEPS).enter();
    let mut routed = false;
    for page in pages {
        routed |= route_recalculated_within(doc, was, *page, steps)?;
    }
    if routed && (*steps == 0 || crate::calc_index::shared_steps_left() == Some(0)) {
        return Err(Problem::past_steps());
    }
    Ok(())
}

/// [`route_recalculated`] within the `steps` of the evaluator a caller shares among its work: the routing takes its own off, and with none left to start with the edit is refused as a
/// recalculation that passes its budget is. → whether a shape was routed (a page that moved none costs nothing and is no refusal).
pub(crate) fn route_recalculated_within(doc: &mut Document, was: &Document, page: u32, steps: &mut u64) -> Result<bool, Problem> {
    let moved = recalculated_shapes(was, doc, page);
    if moved.is_empty() {
        return Ok(false);
    }
    if *steps == 0 || crate::calc_index::shared_steps_left() == Some(0) {
        return Err(Problem::past_steps());
    }
    route_after_sharing(doc, was, page, &moved, &[], &[], steps)?;
    Ok(true)
}

/// The second half of [`settle_forced`], for a caller that has worked the cells out itself: the connectors a command moved (those with an end glued to a shape in
/// `touched`, or to one inside it, or named in `extra` or `forced`) are placed where calc cannot place them and **routed again**, and the jumps of those and of the
/// connectors they cross are made again. `before` is the document as it was before the change that moved them (`ends_moved` compares the ends with it). A refit
/// of a group calls this for the group whose frame moved a connection point a connector is glued to.
pub(in crate::draw) fn route_after(
    doc: &mut Document,
    before: &Document,
    page: u32,
    touched: &[u32],
    extra: &[u32],
    forced: &[u32],
) -> Result<(), Problem> {
    let _call = CallScope::enter();
    let mut steps = Budget::DEFAULT_STEPS;
    note_granted(steps);
    route_after_sharing(doc, before, page, touched, extra, forced, &mut steps)
}

/// [`route_after`] within `steps` of the evaluator, which it takes its own off: a caller that routes on many pages (`route_reached_within`) gives them **one budget**, so that the pages together
/// pass what one page may and not what each of them may.
fn route_after_sharing(
    doc: &mut Document,
    before: &Document,
    page: u32,
    touched: &[u32],
    extra: &[u32],
    forced: &[u32],
    steps: &mut u64,
) -> Result<(), Problem> {
    let limit = EDIT.with(|edit| edit.borrow().as_ref().map(|edit| edit.tries)).unwrap_or(MAX_ROUTED_PER_EDIT);
    let rerouted =
        route_after_within(doc, before, page, touched, extra, forced, Routing { steps, limit, strict: false, anchors: None, follow: &[] })?;
    EDIT.with(|edit| {
        if let Some(edit) = edit.borrow_mut().as_mut() {
            edit.tries = edit.tries.saturating_sub(rerouted.attempted);
            let said = rerouted
                .left
                .into_iter()
                .map(|id| Left::not_routed(page, id))
                .chain(rerouted.not_around.into_iter().map(|id| Left::not_around(page, id)));
            for one in said {
                if edit.left.len() < MAX_LEFT_LISTED {
                    edit.left.push(one);
                } else {
                    edit.unlisted = edit.unlisted.saturating_add(1);
                }
            }
        }
    });
    Ok(())
}

/// What is granted of `want` shapes when `left` are left, and what is left then: never more than asked or than there is, and exactly what is taken off.
fn grant(left: usize, want: usize) -> (usize, usize) {
    let granted = want.min(left);
    (granted, left.saturating_sub(granted))
}

/// Runs `f` with `lanes` for the routes it makes on page `page`: a layout's (`relayout.rs`). A call inside it keeps them.
pub(in crate::draw) fn with_lanes<R>(page: u32, lanes: Lanes, f: impl FnOnce() -> R) -> R {
    let _scope = lanes::LanesScope::enter(page, lanes);
    f()
}

/// Runs `f` with the routing work the edit has left, and takes off what it spent.
pub(in crate::draw) fn with_edit_work<R>(f: impl FnOnce(&mut Work) -> R) -> R {
    let mut work = Work::new(OBSTACLE_STEPS.with(std::cell::Cell::get));
    let out = f(&mut work);
    OBSTACLE_STEPS.with(|left| left.set(work.left()));
    out
}

/// The lanes kept for page `page`, if a layout is routing it.
fn lanes_of(page: u32) -> Option<std::rc::Rc<Lanes>> {
    LANES.with(|held| held.borrow().as_ref().filter(|(on, _)| *on == page).map(|(_, lanes)| std::rc::Rc::clone(lanes)))
}

/// Takes up to `want` shapes from what the edit has left to refresh the fields of the pages it reached: → how many it may.
fn take_field_shapes(want: usize) -> usize {
    FIELD_SHAPES.with(|left| {
        let (granted, rest) = grant(left.get(), want);
        left.set(rest);
        granted
    })
}

/// [`route_after`] within what `routing` allows: the recalculations it makes take their steps off, **whether or not they finish** (a call that routes again has only what the steps before it left), a
/// budget that runs out is the refusal in words, except while what reads the new routes is worked out and `strict` is not set, and past `limit` attempts the connectors that are left, which the
/// edit moved and which are not routed again, are returned with the count of the attempts.
pub(in crate::draw) fn route_after_within(
    doc: &mut Document,
    before: &Document,
    page: u32,
    touched: &[u32],
    extra: &[u32],
    forced: &[u32],
    routing: Routing<'_>,
) -> Result<Rerouted, Problem> {
    let Routing { steps, limit, strict, anchors, follow } = routing;
    let _call = CallScope::enter();
    let mut state = route_phases::PhaseState {
        doc,
        before,
        page,
        touched,
        extra,
        forced,
        steps,
        limit,
        strict,
        anchors,
        follow,
        located: Located::default(),
        reach: BTreeSet::new(),
        inside: BTreeSet::new(),
        pending: Vec::new(),
        left: Vec::new(),
        attempted: 0,
        routed_ids: Vec::new(),
        routed_plans: Vec::new(),
        label_cells: Vec::new(),
        given_up: Vec::new(),
    };
    route_phases::find_changed_shapes(&mut state)?;
    route_phases::find_linked_shapes(&mut state)?;
    route_phases::place_ends_and_find_pending(&mut state)?;
    route_phases::route_glued_connectors(&mut state)?;
    route_phases::list_routed_once(&mut state);
    route_phases::rewrite_jumps(&mut state)?;
    Ok(Rerouted { left: state.left, attempted: state.attempted, routed: state.routed_ids.len(), not_around: state.given_up })
}

/// **The routing of an import**: the connectors `forced` on page `page` are routed as `connector.reset` routes them (their ends placed where the engine's rule
/// puts them, the route makes, the cells that read the routes worked out again), within the `steps` left, which it takes its own off. The own label of a connector in `anchors`
/// is put where the file puts it along the new route, and not on the middle leg. The page is as it was where this refuses. The caller says how many connectors it may route: `forced` is
/// all of them, and none is left to a limit here.
pub(crate) fn route_imported(
    doc: &mut Document,
    page: u32,
    forced: &[u32],
    anchors: &HashMap<u32, label::Anchored>,
    steps: &mut u64,
) -> Result<Imported, Problem> {
    require_page(doc, page)?;
    // The drawing as the import found it: a clone shares what it holds, and it is what the ends that move are compared with.
    let before = doc.clone();
    let _snapshot = crate::drawiofile::room::snapshot(&before);
    let routing = Routing { steps, limit: forced.len(), strict: false, anchors: Some(anchors), follow: &[] };
    match route_after_within(doc, &before, page, &[], &[], forced, routing) {
        Ok(done) => Ok(Imported { attempted: done.attempted, routed: done.routed }),
        Err(problem) => {
            *doc = before;
            Err(problem)
        }
    }
}

/// **The legs of a connector on a connector, after an import**: the connectors `ids` of page `page`, whose ends a route of the connector they are on may have moved, are
/// followed square from where they were in `read`, the drawing the reader made, to where their ends are now, their own labels put where the file puts them
/// (`anchors`), and the cells that read their routes worked out again, within the `steps` left, which it takes its own off. One whose ends did not move keeps its route, and so does one
/// on a locked layer. The page is as it was where this refuses.
pub(crate) fn follow_imported(
    doc: &mut Document,
    read: &Document,
    page: u32,
    ids: &[u32],
    anchors: &HashMap<u32, label::Anchored>,
    steps: &mut u64,
) -> Result<(), Problem> {
    require_page(doc, page)?;
    let was = doc.clone();
    let _snapshot = crate::drawiofile::room::snapshot(&was);
    let routing = Routing { steps, limit: ids.len(), strict: false, anchors: Some(anchors), follow: ids };
    match route_after_within(doc, read, page, &[], &[], &[], routing) {
        Ok(_) => Ok(()),
        Err(problem) => {
            *doc = was;
            Err(problem)
        }
    }
}

/// The cells that read the routes of `plans` and of the connectors `hopped`, whose routes the jump pass wrote (any cell of each connector's first `Geometry` section, which was written
/// whole: the cells that read the whole path and those that read one row's `X`, the rows the route gained and the ones it lost) and the cells in `cells` (the label cells that were written
/// with them), and what reads those, worked out within the `steps` left, which it takes its own off.
fn recalculate_routes(
    doc: &mut Document,
    page: u32,
    plans: &[Planned],
    hopped: Vec<ShapeRef>,
    changed: Vec<(SheetRef, CellAddr)>,
    steps: &mut u64,
) -> Result<(), Problem> {
    // A connector the command routed that was given a jump is in both lists, and its route is listed once.
    let mut listed: HashSet<ShapeRef> = HashSet::new();
    let sections = plans
        .iter()
        .map(|plan| plan.at.clone())
        .chain(hopped)
        .filter(|at| listed.insert(at.clone()))
        .map(|at| (SheetRef::Shape(at), SectionKey::new("Geometry", Some(0))))
        .collect();
    // Nothing may read them: a page that no cell reads a route on is not worked out, and the edit made the one commit it made.
    let changes = Changes { cells: changed, sections, only_if_read: true, ..Changes::default() };
    commit_within(doc, page, &changes, steps)
}

fn note_granted(steps: u64) {
    crate::tally::draw::steps_granted(steps);
}

fn note_attempted(n: usize) {
    crate::tally::draw::connector_attempted(n);
}

fn note_routed(n: usize) {
    crate::tally::draw::connector_routed(n);
}

/// After the text of a shape changed: the cells that read it (`SHAPETEXT(TheText)`, `TEXTWIDTH(TheText)`, a reference to `Sheet.4!TheText`) and
/// what reads those are worked out again, and no others. For this the text is a cell of the shape, `TheText`, so
/// `calc` finds its readers as it finds those of any cell. Nothing is compared with an earlier document: the text is all that changed, and a
/// page that `changes_between` would work out whole (a tree too large to index) is not worked out whole for it.
pub(in crate::draw) fn settle_text(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    require_page(doc, page)?;
    let changes = Changes { cells: vec![(SheetRef::Shape(at.clone()), CellAddr::direct("TheText"))], ..Changes::default() };
    commit(doc, page, &changes)
}

/// After a command changed the pages themselves (a page added, copied, renamed, deleted, moved, made a background): the cells whose formulas name a page that the change gave another
/// reading, or read the list of pages (`PAGENAME()`, `PAGECOUNT()`), are worked out in one commit, in the budget of the evaluator, and **the connectors glued to the shapes of every page
/// they moved are routed again** (gap F40). `before` is the document as the command found it: what the change gave another reading is found by comparing the lists of pages
/// ([`PageNames::between`]), which costs a comparison by pointer of each page for a change that gave nothing another reading. A commit the budget does not cover refuses the command, in
/// words, with nothing changed.
pub(crate) fn settle_pages(doc: &mut Document, before: &Document) -> Result<(), Problem> {
    let names = PageNames::between(before, doc);
    if names.is_empty() {
        return Ok(());
    }
    // The page of the commit is only the one its graph is made for: the readers are found by what the listing says, and the commit goes to the page of the first (`calc::commit_changed_across`).
    let Some(first) = doc.pages.iter().next().map(|p| p.id) else { return Ok(()) };
    let changes = Changes { page_names: names, ..Changes::default() };
    commit_routing(doc, first, &changes, None).map_err(|problem| {
        if !problem.past_steps {
            return problem;
        }
        Problem::failed(format!(
            "the cells that read pages are too large to work out again after this change to the pages (they share {} steps of the evaluator): nothing was changed",
            Budget::DEFAULT_STEPS
        ))
    })
}

/// After a command gave masters or styles other names (one renamed, added or taken away: a drop that brings a master, a paste that brings one, the `Theme` style made): the cells whose
/// formulas read those names are worked out in one commit, in the budget of the evaluator, and **the connectors glued to the shapes of every page they moved are routed again**
/// (gap F40). `before` is the document as the command found it: what was given another reading is found by comparing the lists of masters and styles ([`PartNames::between`]), which costs a
/// comparison by pointer of each for a change that gave nothing another reading, and nothing is worked out for such a change. A commit the budget does not cover refuses the command, in words,
/// with nothing changed.
pub(crate) fn settle_part_names(doc: &mut Document, before: &Document) -> Result<(), Problem> {
    let names = PartNames::between(before, doc);
    if names.is_empty() {
        return Ok(());
    }
    // As for the pages ([`settle_pages`]): the page of the commit is only the one its graph is made for.
    let Some(first) = doc.pages.iter().next().map(|p| p.id) else { return Ok(()) };
    let changes = Changes { part_names: names, ..Changes::default() };
    commit_routing(doc, first, &changes, None).map_err(|problem| {
        if !problem.past_steps {
            return problem;
        }
        Problem::failed(format!(
            "the cells that read masters and styles by name are too large to work out again after this change (they share {} steps of the evaluator): nothing was changed",
            Budget::DEFAULT_STEPS
        ))
    })
}

/// [`settle_text`] within `steps` of the evaluator, **the routing of the pages it reached included**, which it takes what it took off, whether or not it finished. A budget that runs out is the
/// refusal [`commit_within`] gives. The fields of a reached page are refreshed by this, so that what their texts' commits take comes off the budget the routing of the pages the first commit
/// reached shares.
pub(in crate::draw) fn settle_text_within(doc: &mut Document, page: u32, at: &ShapeRef, steps: &mut u64) -> Result<(), Problem> {
    require_page(doc, page)?;
    let changes = Changes { cells: vec![(SheetRef::Shape(at.clone()), CellAddr::direct("TheText"))], ..Changes::default() };
    commit_within(doc, page, &changes, steps)
}

/// After cells were written by an edit that moved nothing (a replacement of texts, names and the values of shape data): the cells in `cells` and what reads them are
/// worked out again, and no others, in one commit for the page. A text is a cell of its shape, `TheText`, so its readers are found as any cell's are. **The connectors glued to the shapes
/// that recalculation moved or resized are routed again** ([`route_recalculated`]): the edit moved nothing itself, but a cell a formula reads can.
pub(crate) fn settle_cells(doc: &mut Document, page: u32, changed: Vec<(SheetRef, CellAddr)>) -> Result<(), Problem> {
    let written = doc.clone();
    if !work_out_cells(doc, page, changed)? {
        return Ok(());
    }
    // A text or a value that a formula reads may resize the shape that reads it: the connectors glued to it follow.
    route_recalculated(doc, &written, page)
}

/// [`settle_cells`] for the cells of several pages (a replacement over a drawing): each page's cells are worked out in a commit of its own, and the connectors glued to the shapes that
/// any of them moved are routed again **within one budget of steps for the call** ([`route_recalculated_pages`]), not a budget for each page. `was` is the drawing before the call's writes.
pub(crate) fn settle_cells_on_pages(doc: &mut Document, was: &Document, pages: Vec<(u32, Vec<(SheetRef, CellAddr)>)>) -> Result<(), Problem> {
    for (page, changed) in pages {
        work_out_cells(doc, page, changed)?;
    }
    route_recalculated_pages(doc, was)
}

/// The commit of `cells` and what reads them on `page`, and the refresh of the fields they changed: → whether there was a cell to work out.
fn work_out_cells(doc: &mut Document, page: u32, changed: Vec<(SheetRef, CellAddr)>) -> Result<bool, Problem> {
    require_page(doc, page)?;
    if changed.is_empty() {
        return Ok(false);
    }
    let changes = Changes { cells: changed, ..Changes::default() };
    commit(doc, page, &changes)?;
    crate::draw::fields::refresh_changed(doc, page, &changes.cells);
    Ok(true)
}

/// After an edit that changed where shapes are kept and not where they draw (group, ungroup, paste): the cells in `changes` are worked out
/// with what reads them. **No end is placed by the engine's rule and no route is made again.** The shapes are carried together, each cell that
/// holds a place carried with them (a glued end's cached value too, [`crate::draw::lift`]), so the ends are where they were; a route is rows in the
/// connector's own frame, which does not change, so the rows a connector has are the route it keeps (a reroute would replace the route of a
/// connector of a file with ours, and a placement the place the file's own application chose).
///
/// `changes` is made by the caller and not by `changes_between`: a shape that is moved to another list is new to that comparison, and every cell
/// of it counts as changed, which works out cells nobody edited (a file's saved value would be replaced by this evaluator's where they differ).
/// The caller names the cells it wrote, the pose cells of the shapes whose parent changed, and the cells of those that carry a point
/// between frames.
pub(in crate::draw) fn settle_kept(doc: &mut Document, page: u32, changes: &Changes) -> Result<(), Problem> {
    require_page(doc, page)?;
    // A shape carried to another frame has its pin written: a hold to a guide it had is broken. The cells the release writes hold
    // the values they had, so nothing reads them differently.
    crate::snap::hold::release_broken(doc, page, &changes.cells)?;
    commit(doc, page, changes)
}

/// [`settle_kept`] within `steps` of the evaluator's budget (the memory is the default): the caller shares one budget among many commits, and each takes what it used off, whether or not it
/// finished. A budget that runs out is the refusal [`commit`] gives.
pub(in crate::draw) fn settle_kept_within(doc: &mut Document, page: u32, changes: &Changes, steps: &mut u64) -> Result<(), Problem> {
    require_page(doc, page)?;
    crate::snap::hold::release_broken(doc, page, changes.cells.as_slice())?;
    commit_within(doc, page, changes, steps)
}

/// After a route was written outside the routing of an edit (a leg moved by hand, the hops of the jump pass): the cells that read any cell of the first `Geometry` section of each of
/// `connectors` and the cells in `cells` (a label's, written with a route), and what reads those, are worked out, and no others (`Changes::only_if_read`). The same work
/// [`route_after_within`] does for the routes it writes, in the budget a commit has when no edit shares one; a page that nothing reads a route on makes no commit. A budget that runs
/// out is the refusal [`commit`] gives.
pub(in crate::draw) fn recalculate_written(
    doc: &mut Document,
    page: u32,
    connectors: &[ShapeRef],
    changed: Vec<(SheetRef, CellAddr)>,
) -> Result<(), Problem> {
    let sections = connectors.iter().map(|at| (SheetRef::Shape(at.clone()), SectionKey::new("Geometry", Some(0)))).collect();
    recalculate_sections(doc, page, sections, changed)
}

/// [`recalculate_written`] for the sections it is told were written whole, which are not only the first `Geometry` section of a shape: Reverse Ends writes every section of a shape's path.
pub(in crate::draw) fn recalculate_sections(
    doc: &mut Document,
    page: u32,
    sections: Vec<(SheetRef, SectionKey)>,
    changed: Vec<(SheetRef, CellAddr)>,
) -> Result<(), Problem> {
    commit(doc, page, &Changes { cells: changed, sections, only_if_read: true, ..Changes::default() })
}

/// The commit of `changes` within `steps`, **the routing of the connectors of the pages it reached included** (the commits a refit of a group and the placing of a
/// glued end make reached the pages that read what they wrote, and left their connectors where they were), which takes its steps from the same budget. **What it takes comes off `steps` whether
/// or not it finishes**: after a commit that passed its budget the call has only what that commit did not take.
pub(in crate::draw) fn commit_within(doc: &mut Document, page: u32, changes: &Changes, steps: &mut u64) -> Result<(), Problem> {
    let _call = CallScope::enter();
    // A drawing of one page has no other page for a commit to reach, and keeps no copy of the document for it.
    let was = (doc.pages.len() >= 2).then(|| doc.clone());
    crate::drawiofile::room::observe(doc)?;
    let _snapshot = was.as_ref().and_then(crate::drawiofile::room::snapshot);
    let budget = Budget { steps: *steps, bytes: Budget::DEFAULT_BYTES };
    let report = commit_changed(doc, &budget, crate::measure::eval_options(), page, changes);
    *steps = steps.saturating_sub(report.stats.steps);
    crate::drawiofile::room::observe(doc)?;
    if report.budget_exhausted || report.memory_exhausted {
        return Err(Problem::past_steps());
    }
    match was {
        Some(was) => {
            let reached = reached_pages(&was, doc, Some(page));
            route_reached_within(doc, &was, reached, steps)
        }
        None => Ok(()),
    }
}

/// The recalculation of what the edit changed, compared with `before`.
fn recalculate(doc: &mut Document, before: &Document, page: u32) -> Result<(), Problem> {
    let changes = changes_between(before, doc, page);
    commit(doc, page, &changes)
}

/// [`recalculate`] within the `steps` left, which it takes its own off.
fn recalculate_within(doc: &mut Document, before: &Document, page: u32, steps: &mut u64) -> Result<(), Problem> {
    let changes = changes_between(before, doc, page);
    commit_within(doc, page, &changes, steps)
}

/// The recalculation of the cells `changes` names and what reads them, **and the routing of the connectors glued to the shapes of the other pages that it moved**: this is the settle step
/// every command that changes a cell goes through, so a command that moves, resizes, formats or edits the data of a shape reaches the pages that read it (`Pages[..]`) and routes what is glued
/// there as it routes what is glued on its own page.
pub(crate) fn commit(doc: &mut Document, page: u32, changes: &Changes) -> Result<(), Problem> {
    commit_routing(doc, page, changes, Some(page))
}

/// [`commit`] that leaves the routes of the page `own` to the caller (`None`: of no page): the connectors of every other page the commit worked a cell out on are routed again.
fn commit_routing(doc: &mut Document, page: u32, changes: &Changes, own: Option<u32>) -> Result<(), Problem> {
    let _call = CallScope::enter();
    // Only a caller that handles the sole page itself can skip the comparison after the commit.
    let was = (own.is_none() || doc.pages.len() >= 2).then(|| doc.clone());
    // A data graphic's tag shows a field of another shape's data, which a change of that data recalculates.
    let watched = crate::draw::data_graphic::watch(doc, changes);
    let report = commit_changed(doc, &Budget::default(), crate::measure::eval_options(), page, changes);
    if report.budget_exhausted || report.memory_exhausted {
        return Err(Problem::past_steps());
    }
    if let Some(before) = watched {
        crate::draw::data_graphic::refresh_tags(doc, page, &before, changes)?;
    }
    let Some(was) = was else { return Ok(()) };
    let reached = reached_pages(&was, doc, own);
    // A budget is handed out only where a page is reached.
    if reached.is_empty() {
        return Ok(());
    }
    let mut steps = Budget::DEFAULT_STEPS;
    note_granted(steps);
    route_reached_within(doc, &was, reached, &mut steps)
}

/// [`commit`] for a commit that has no page of its own to leave to its caller (the cells of the sheets no page holds, `unpaged::work_out`): the connectors of **every** page it reached are routed again.
pub(in crate::draw) fn commit_reaching_all(doc: &mut Document, page: u32, changes: &Changes) -> Result<(), Problem> {
    commit_routing(doc, page, changes, None)
}

/// The pages a commit reached: those other than `except` that differ from `was`, the document before it. They are found by pointer (a page the commit did not write is the same allocation).
fn reached_pages(was: &Document, doc: &Document, except: Option<u32>) -> Vec<u32> {
    changed_pages(was, doc).into_iter().filter(|id| Some(*id) != except).collect()
}

/// After a commit: the connectors glued to a shape of one of the pages `reached` ([`reached_pages`]) whose pose, size or outline cells the commit worked out are routed again, as after a change
/// made to the shape itself, and **the fields in the text of the shapes of those pages whose cells the commit worked out are refreshed**, as those of the edited page are.
/// `was` is the document before the commit. A page is compared with its own copy before, so the cost is what the commit wrote. **The pages share one budget of the evaluator's
/// steps, `steps`** (a page of its own is `Budget::DEFAULT_STEPS`, and the pages a commit reached together are no more), each routing and each refresh of fields taking off what it used; once it
/// is spent the commit is refused, as a recalculation that passes its budget is, and the tries are the edit's, shared with every other routing ([`MAX_ROUTED_PER_EDIT`]), as are the shapes whose
/// fields are refreshed ([`crate::draw::fields::MAX_AUTO_SHAPES`] in all). **A routing or a refresh that is itself a commit that reaches pages** (a glued end placed, the text of a field worked out)
/// routes the pages it reaches in its turn, to at most [`MAX_REACH_DEPTH`] deep.
fn route_reached_within(doc: &mut Document, was: &Document, reached: Vec<u32>, steps: &mut u64) -> Result<(), Problem> {
    if reached.is_empty() {
        return Ok(());
    }
    let Some(_depth) = ReachDepth::enter() else {
        return Err(Problem::failed(format!(
            "the pages this edit reaches change one another through more than {MAX_REACH_DEPTH} recalculations one after the other, and the edit is too deep to finish: nothing was changed"
        )));
    };
    let base = comparison_base(was, doc);
    let _snapshot = crate::drawiofile::room::snapshot(&base);
    for id in reached {
        let changes = changes_between(&base, doc, id);
        // A field shows what the cell it reads is now: the shapes of the page whose cells the commit worked out.
        crate::draw::fields::refresh_reached(doc, id, &changes.cells, take_field_shapes, steps)?;
        let mut moved: Vec<u32> = changes
            .cells
            .iter()
            .filter(|(_, addr)| moves_shape(addr))
            .filter_map(|(sheet, _)| match sheet {
                SheetRef::Shape(at) if matches!(at.owner, Owner::Page(_)) => doc.shape(at).map(|shape| shape.id),
                _ => None,
            })
            .collect();
        moved.sort_unstable();
        moved.dedup();
        if !moved.is_empty() {
            if *steps == 0 {
                return Err(Problem::past_steps());
            }
            route_after_sharing(doc, was, id, &moved, &[], &[], steps)?;
        }
    }
    Ok(())
}

/// The `ID`s of the shapes in `touched` and of everything inside them (a connector glued to a member of a group that moved has followed it), and
/// of the shapes strictly inside them: the members, not the shapes the command named (a connector the command changes itself is not
/// a connector that is inside a shape it changed). `paths` holds where each of `touched` is (one walk of the page, `scan`): the first shape with its `ID`,
/// as `find_shape` gives it.
fn reach_of(doc: &Document, paths: &Located, touched: &[u32]) -> (BTreeSet<u32>, BTreeSet<u32>) {
    let mut out: BTreeSet<u32> = touched.iter().copied().collect();
    let mut inside: BTreeSet<u32> = BTreeSet::new();
    for id in touched {
        if let Some(shape) = paths.get(id).and_then(|at| doc.shape(at)) {
            let ids = subtree_ids(shape);
            out.extend(ids.iter().copied());
            // The first is the shape itself.
            inside.extend(ids.into_iter().skip(1));
        }
    }
    (out, inside)
}

/// Whether a cell of the shape holds an error from its last evaluation: a glue formula that did not work out.
pub(crate) fn has_error(reader: &Reader<'_>, sheet: &diacraft_doc::SheetRef, name: &str) -> bool {
    reader.resolver().resolve(sheet, &diacraft_doc::CellAddr::direct(name)).is_some_and(|found| found.value.cell.is_some_and(|c| c.error.is_some()))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/sheet/settle/budget_tests.rs"]
mod budget_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/sheet/settle/name_tests.rs"]
mod name_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/sheet/settle/tests.rs"]
mod tests;
