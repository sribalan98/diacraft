//! What an Update does: the shapes of the window go into the master (made plain first, as the shapes of a copy are), the instances follow the master, the connectors glued to its points follow
//! the points, and the pages that use the master are worked out again. It is worked out before it is written ([`plan`] reads, [`apply`] writes), so that a refusal changes nothing.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::Budget;
use diacraft_doc::{CellAddr, Connects, Document, MAX_SHAPE_DEPTH, Owner, SectionKey, ShapeList, ShapeRef, Sheet};

use super::UpdateCaps;
use super::open::WINDOW_PAGE;
use super::points::{self, PointChange};
use super::refresh::{self, Plan};
use super::taken::Taken;
use crate::calc_index::SharedSteps;
use crate::draw::conn_points::{follow_rows, shapes_with_glued_points};
use crate::draw::conn_refs::ScanWork;
use crate::draw::{Problem, below, drop_scale, settle, unlink_master};
use crate::stencil::bring_shapes;
use crate::stencil::document_stencil::MAX_SCANNED_SHAPES;

/// The words of an Update of a master that is no longer in the document.
const GONE: &str = "The master is no longer in the drawing: close the window without updating.";

/// The words of an Update of a window with no shape in it.
const NO_SHAPE: &str = "A master needs at least one shape: draw one in the window, or close the window without updating.";

/// The most cells of the master that hold another literal than they did, which one Update gives the instances' saved values.
const MOST_LITERALS: usize = 200_000;

/// The most saved values one Update looks at on instances: the cells that changed, for each instance.
const MOST_REFRESHES: usize = 4_000_000;

/// What an Update is going to do, worked out and not yet written.
pub(crate) struct Update {
    master: u32,
    /// The window's document with every master it holds made plain: where the styles, colours and faces of the shapes are brought from.
    window: Document,
    sheet: Arc<Sheet>,
    shapes: ShapeList,
    connects: Connects,
    /// Whether the window holds other styles, colours or faces than the drawing.
    brings: bool,
    instances: Plan,
    points: Vec<PointChange>,
    /// For each shape of the master, the cells directly under it that hold a literal where they held a formula or another literal.
    literals: HashMap<u32, Vec<CellAddr>>,
    /// The shapes whose connection points could not be followed (a row with no `IX`).
    unreadable: Vec<u32>,
}

/// What an Update did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Done {
    /// Whether the document is not as it was.
    pub changed: bool,
    /// The instances of the master.
    pub instances: usize,
    /// The instances whose members or kind changed.
    pub updated: usize,
    pub added: usize,
    pub removed: usize,
    /// The ends of connectors put on the whole shape because their point is gone.
    pub reglued: usize,
    /// The ends of connectors that came off a member the Update took away and are plain points where they were.
    pub unglued: usize,
    /// The shapes of the master whose connection points could not be followed.
    pub unreadable: Vec<u32>,
    /// For each page that got new members, the highest `ID` given on it.
    pub highest: Vec<(u32, u32)>,
}

/// The window's document with every shape that came from a master made a plain shape: a master dropped in the window is the window's own and is not carried into the drawing, so a shape
/// that stands for it is given what it gave, deepest first.
pub(crate) fn plain_window(window: &Document) -> Result<Document, Problem> {
    let mut doc = window.clone();
    let owner = Owner::Page(WINDOW_PAGE);
    let tops = doc.page(WINDOW_PAGE).map_or(0, |page| page.shapes.len());
    let mut linked: Vec<ShapeRef> = Vec::new();
    for k in 0..tops {
        let top = ShapeRef::top(owner, u32::try_from(k).map_err(|_| Problem::failed(NO_SHAPE))?);
        for at in std::iter::once(top.clone()).chain(below(&doc, &top)) {
            if doc.shape(&at).is_some_and(|shape| shape.master.is_some() || shape.master_shape.is_some()) {
                linked.push(at);
            }
        }
    }
    let mut written = Vec::new();
    for at in linked.iter().rev() {
        written.extend(unlink_master(&mut doc, WINDOW_PAGE, at)?);
    }
    drop_scale::recalculate(&mut doc, WINDOW_PAGE, written)?;
    Ok(doc)
}

/// The cells directly under `now` that hold a literal where `was` held a formula or another literal (`diacraft_calc::holds_new_literal`, the rule a write to a stored master follows too).
fn changed_literals(was: &Sheet, now: &Sheet) -> Vec<CellAddr> {
    now.cells
        .iter()
        .filter(|&(name, cell)| diacraft_calc::holds_new_literal(was.cell(name.as_str()), cell))
        .map(|(name, _)| CellAddr::direct(name.as_str()))
        .collect()
}

/// For each shape of `new` that `old` held with other cells, the literals that changed: what an instance that kept the result of the old cell is given.
fn literals_of(old: &ShapeList, new: &ShapeList) -> Result<HashMap<u32, Vec<CellAddr>>, Problem> {
    let was = points::shapes_by_id(old)?;
    let mut out: HashMap<u32, Vec<CellAddr>> = HashMap::new();
    let (mut read, mut cells) = (0_usize, 0_usize);
    let mut stack: Vec<(&ShapeList, usize)> = vec![(new, 0)];
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        read = read.saturating_add(1);
        if read > MAX_SCANNED_SHAPES || cells > MOST_LITERALS {
            return Err(Problem::failed("The master is too large to work out the instances' values: nothing was changed."));
        }
        let before = was.get(&shape.id).filter(|before| !shape.del && !Arc::ptr_eq(&before.sheet, &shape.sheet));
        let changed = before.map(|before| changed_literals(&before.sheet, &shape.sheet)).unwrap_or_default();
        if !changed.is_empty() {
            cells = cells.saturating_add(changed.len());
            out.entry(shape.id).or_default().extend(changed);
        }
        if stack.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    Ok(out)
}

/// Works out what an Update of the master `master` of `doc` by `window` does, and refuses it, in words, when it is more than `caps` allow. `ids` says, for a page, the highest `ID` the page has
/// had and how many shapes it holds. Nothing is written.
pub(crate) fn plan(doc: &Document, window: &Document, master: u32, caps: &UpdateCaps, ids: &dyn Fn(u32) -> (u32, usize)) -> Result<Update, Problem> {
    let _shared = SharedSteps::enter(Budget::DEFAULT_STEPS);
    let old = doc.master(master).ok_or_else(|| Problem::failed(GONE))?;
    let plain = plain_window(window)?;
    let page = plain.page(WINDOW_PAGE).ok_or_else(|| Problem::failed(NO_SHAPE))?;
    if page.shapes.iter().all(|shape| shape.del) {
        return Err(Problem::failed(NO_SHAPE));
    }
    let (sheet, shapes, connects) = (Arc::clone(&page.sheet), page.shapes.clone(), page.connects.clone());
    let found = refresh::find(doc, old, caps)?;
    let literals = if found.is_empty() { HashMap::new() } else { literals_of(&old.shapes, &shapes)? };
    if found.len().saturating_mul(literals.values().map(Vec::len).sum::<usize>()) > MOST_REFRESHES {
        return Err(refresh::too_many(old));
    }
    let instances = refresh::plan(doc, old, &shapes, found, ids, caps)?;
    let (points, unreadable) = points::diff(&old.shapes, &shapes)?;
    let brings = window.styles != doc.styles || window.colors != doc.colors || window.fonts != doc.fonts;
    Ok(Update { master, window: plain, sheet, shapes, connects, brings, instances, points, literals, unreadable })
}

/// **Where an Update draws the master's icon again** when `IconUpdate` is not 0. The command that draws it (`master.update_icon`) is a task of its own, and until it is built an Update leaves
/// `Icon` and `IconUpdate` exactly as they were.
fn redraw_icon(_doc: &mut Document, _master: u32) -> Result<(), Problem> {
    Ok(())
}

/// Makes the connectors glued to the points of the shapes that stand for a shape of the master follow what became of the points. → the ends put on the whole shape.
fn follow_points(doc: &mut Document, update: &Update) -> Result<usize, Problem> {
    if update.points.is_empty() {
        return Ok(0);
    }
    let wanted: HashSet<u32> = update.points.iter().map(|change| change.shape).collect();
    let mut standing: HashMap<u32, Vec<(u32, ShapeRef, u32)>> = HashMap::new();
    for at in &update.instances.instances {
        for stand in refresh::standing(doc, at, update.instances.top) {
            if wanted.contains(&stand.stands_for) {
                standing.entry(stand.stands_for).or_default().push((at.page, stand.at, stand.id));
            }
        }
    }
    let (mut work, mut glued_on, mut whole) = (ScanWork::new(), HashMap::<u32, HashSet<u32>>::new(), 0_usize);
    let own = SectionKey::new("Connection", None);
    for change in &update.points {
        for (page, at, id) in standing.get(&change.shape).map_or(&[][..], Vec::as_slice) {
            let glued = glued_on.entry(*page).or_insert_with(|| shapes_with_glued_points(doc, *page));
            if !glued.contains(id) || doc.shape(at).is_none_or(|shape| shape.sheet.section(&own).is_some()) {
                continue;
            }
            whole = whole.saturating_add(follow_rows(doc, *page, *id, &change.map, &change.lost, &mut work)?);
        }
    }
    Ok(whole)
}

/// Gives the cells an instance holds as inherited the literal the master holds now: the instance kept the result of what the master held in the cell, and would read that. The rule is the
/// one a write to a stored master follows (`diacraft_calc::refresh_inherited_literals`), run over the master as the Update left it.
fn refresh_held(doc: &mut Document, update: &Update) -> Result<(), Problem> {
    let sources: Vec<(ShapeRef, CellAddr)> = update
        .literals
        .iter()
        .filter_map(|(id, addrs)| {
            let at = doc.find_shape(Owner::Master(update.master), *id)?;
            Some(addrs.iter().map(move |addr| (at.clone(), addr.clone())))
        })
        .flatten()
        .collect();
    if sources.is_empty() {
        return Ok(());
    }
    let finished = crate::calc_index::ask(|_, budget, options| diacraft_calc::refresh_inherited_literals(doc, &sources, budget, options))?;
    if finished {
        Ok(())
    } else {
        Err(Problem::failed(
            "The drawing is too large to give the instances the values of the master within the recalculation budget: nothing was changed.",
        ))
    }
}

/// Writes an Update into `doc`, which the caller edits as a copy and drops on an error: the master, the instances' members, the connectors, and every page that uses the master worked out again.
pub(crate) fn apply(doc: &mut Document, mut update: Update) -> Result<Done, Problem> {
    let _shared = SharedSteps::enter(Budget::DEFAULT_STEPS);
    let before = doc.clone();
    let at = doc.masters.iter().position(|m| m.id == update.master).ok_or_else(|| Problem::failed(GONE))?;
    let shapes = if update.brings {
        bring_shapes(doc, &update.window, &update.shapes)
            .map_err(|why| Problem::failed(format!("The styles, colours or faces of the window cannot be brought into the drawing: {why}")))?
    } else {
        update.shapes.clone()
    };
    let tables = doc.styles != before.styles || doc.colors != before.colors || doc.fonts != before.fonts;
    let master_changed =
        before.master(update.master).is_none_or(|old| old.sheet != update.sheet || old.shapes != shapes || old.connects != update.connects);
    if master_changed {
        let slot = doc.masters.get_mut(at).ok_or_else(|| Problem::failed(GONE))?;
        let master = Arc::make_mut(slot);
        master.sheet = Arc::clone(&update.sheet);
        master.edit_shapes(|list| *list = shapes);
        master.connects = update.connects.clone();
    }
    let changes = update.instances.take_changes();
    let updated = changes.list().len();
    let taken = Taken::forget(doc, changes.list())?;
    refresh::write(doc, changes)?;
    let reglued = follow_points(doc, &update)?;
    redraw_icon(doc, update.master)?;
    refresh_held(doc, &update)?;
    taken.take_out_extras(doc)?;
    for (page, ids) in &update.instances.touched {
        settle(doc, &before, *page, ids, taken.unglued(*page))?;
    }
    taken.refresh_jumps(doc, &before)?;
    let highest = update.instances.highest.iter().map(|(page, id)| (*page, *id)).collect();
    Ok(Done {
        changed: master_changed || tables || updated > 0,
        instances: update.instances.instances.len(),
        updated,
        added: update.instances.added,
        removed: update.instances.removed,
        reglued,
        unglued: taken.ends(),
        unreadable: update.unreadable,
        highest,
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/master_window/update/tests.rs"]
mod tests;
