//! Callouts: the ties between a callout and its shape, adding one from the gallery, moving its leader's end, and what moves, copies and deletes with
//! the shape it is tied to. The gallery's shapes are the
//! stencil family's (`stencil/families/drawn/callout.rs`).
//!
//! The rules are in `docs/commands/containers.md`, "Callouts".
//! The tie is held on both sides, in the `Relationships` cells: the callout's `DEPENDSON(6, ...)` and the target's `DEPENDSON(3, ...)`; a call of
//! another code, or a target that cannot be read as `Sheet.<id>`, is kept as it is. A shape has at most [`MAX_CALLOUTS_PER_SHAPE`] callouts, and at
//! most [`MAX_FOLLOWING`] follow one edit (`followers`).

pub mod callout_fields;
pub mod callout_preview;

mod add_phases;

pub use super::ties::MAX_TIE_MARKS;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, Document, FormulaSlot, MAX_SHAPES_PER_PAGE, Owner, Resolver, RowKey, SectionKey, Shape, ShapeRef, ShapeType, Sheet,
    SheetRef, Value,
};
use diacraft_sort::SharedSort as _;

use super::read::Reader;
use super::route::P;
use super::scan::{scan, scan_every};
use super::ties::{CALLOUTS, LIST_MEMBERS, MEMBERS, TARGET, Ties};
use super::{Problem, checked, require_page, require_shape, write_cells};
use crate::stencil::{CalloutStyle, free_tip_cells, tied_tip_cells};

/// The most callouts one shape has.
pub const MAX_CALLOUTS_PER_SHAPE: usize = 256;

/// The most callouts that follow one edit (a move, a place), the callouts of callouts counted.
pub const MAX_FOLLOWING: usize = 20_000;

/// Most rounds of finding the callouts of callouts, and most links of a chain of callouts walked for a circle.
const MAX_ROUNDS: usize = 16;
const MAX_CHAIN: usize = 64;

/// The gap between a target's box and the callout beside it, in inches.
const GAP: f64 = 0.3;

// ---- what is asked about a callout -------------------------------------------------------------------------------------------

/// What a shape is to callouts.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    /// The callouts tied to the shape.
    pub callouts: Vec<u32>,
    /// The shape the callout points at.
    pub target: Option<u32>,
    /// Whether the shape is a callout.
    pub is_callout: bool,
    /// The gallery tile's id of a callout DiaCraft made.
    pub style: Option<String>,
    /// Where the end of the leader is on the page, in drawing units, for a callout DiaCraft made.
    pub tip: Option<P>,
    /// The shape that holds the words of a callout DiaCraft made: the callout itself, or the member on top of a design that is a group.
    pub words: Option<u32>,
    /// For a callout of a reference style that a drawing holds (a master of that universal name), the DiaCraft tile nearest to it.
    pub nearest: Option<&'static str>,
}

// ---- adding callouts --------------------------------------------------------------------------------------------------------

/// A callout made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Added {
    /// The new shape's `ID`.
    pub id: u32,
    /// The shape it is tied to.
    pub target: Option<u32>,
    /// The members the callout holds (a design of several paints), whose `ID`s follow its own: 0 for a single shape.
    pub members: u32,
}

// ---- what a delete takes ---------------------------------------------------------------------------------------------------

/// What deleting shapes takes besides them.
#[derive(Debug, Default)]
pub(crate) struct DeleteExtra {
    /// The paths of the callouts that go with them.
    pub paths: Vec<Vec<u32>>,
    /// The `ID`s of those and of everything inside them.
    pub gone: BTreeSet<u32>,
    /// The writes that take a callout that goes out of the `Relationships` of the shape it points at, which stays.
    pub writes: Vec<(SheetRef, CellAddr, CellEdit)>,
}

impl Added {
    /// The highest `ID` the callout took.
    pub(crate) fn last_id(&self) -> u32 {
        self.id.saturating_add(self.members)
    }
}

/// The text of a `User` row's `Value`, held by the shape itself.
fn user_text(shape: &Shape, row: &str) -> Option<String> {
    let section = shape.sheet.section(&SectionKey::new("User", None))?;
    let row = section.row(&RowKey::name(row))?;
    row.cells.get("Value")?.value.as_ref().map(|v| v.text().to_owned())
}

/// The text of a `User` row's `Value`, the shape's own or its master's.
pub(super) fn effective_user_text(doc: &Document, at: &ShapeRef, row: &str) -> Option<String> {
    let address = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at.clone()), &address)?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// Whether the shape says it is a callout: `User.msvStructureType`, of its own or its master's, or a tie to a shape it points at.
fn is_callout(doc: &Document, at: &ShapeRef, shape: &Shape) -> bool {
    effective_user_text(doc, at, "msvStructureType").is_some_and(|t| t.trim() == "Callout")
        || Ties::of_shape(shape).is_some_and(|t| !t.targets(TARGET).is_empty())
}

/// Whether DiaCraft keeps the end of the shape's leader in `Scratch` row 0: a callout of the gallery, or a data callout.
fn holds_tip(doc: &Document, at: &ShapeRef, shape: &Shape) -> bool {
    style_of(shape).is_some() || effective_user_text(doc, at, super::callout_fields::MARK_ROW).is_some()
}

/// The gallery tile's id a callout DiaCraft made holds, and so whether it holds a tip DiaCraft can move.
fn style_of(shape: &Shape) -> Option<String> {
    user_text(shape, "CalloutStyle")
}

fn tip_addr(cell: &str) -> CellAddr {
    CellAddr::in_row("Scratch", None, RowKey::Ix(0), cell)
}

/// What shape `id` of a page is to callouts.
pub fn info(doc: &Document, page: u32, id: u32) -> Result<Info, Problem> {
    let at = require_shape(doc, page, id)?;
    let shape = doc.shape(&at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let ties = Ties::of_sheet(&reader, &sheet);
    let style = style_of(shape);
    let ours = holds_tip(doc, &at, shape);
    let tip = ours.then(|| reader.to_page(&at, (reader.addr_number(&sheet, &tip_addr("X")), reader.addr_number(&sheet, &tip_addr("Y")))));
    // The words of a design of several paints are the member on top (`stencil/families/drawn/callout/decor.rs`).
    let words = ours.then(|| shape.children.iter().next_back().map_or(shape.id, |member| member.id));
    let says = is_callout(doc, &at, shape);
    let nearest = if says && !ours { nearest_tile(doc, shape) } else { None };
    Ok(Info { callouts: ties.targets(CALLOUTS), target: ties.targets(TARGET).first().copied(), is_callout: says, style, tip, words, nearest })
}

/// The tile nearest to the master of `shape`, when the master is one of the reference gallery's styles (by its universal name, or its name).
fn nearest_tile(doc: &Document, shape: &Shape) -> Option<&'static str> {
    let master = doc.master(shape.master?)?;
    master.name_u.as_deref().and_then(CalloutStyle::nearest_to).or_else(|| master.name.as_deref().and_then(CalloutStyle::nearest_to))
}

// ---- tying and untying ------------------------------------------------------------------------------------------------------

/// Whether a callout may be tied to a target, or why not, in words.
fn check_tie(doc: &Document, page: u32, callout: u32, target: u32) -> Result<(ShapeRef, ShapeRef), Problem> {
    if callout == target {
        return Err(Problem::bad(format!("shape {callout} cannot point at itself")));
    }
    let c_at = require_shape(doc, page, callout)?;
    let t_at = require_shape(doc, page, target)?;
    let c_shape = doc.shape(&c_at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let t_shape = doc.shape(&t_at).ok_or_else(|| Problem::failed("the shape went away"))?;
    if !is_callout(doc, &c_at, c_shape) {
        return Err(Problem::bad(format!("shape {callout} is not a callout (its User.msvStructureType is not Callout)")));
    }
    if c_at.path.len() != 1 {
        return Err(Problem::bad(format!(
            "callout {callout} is inside a group: a callout is tied to a shape from the page's top level (take it out of the group)"
        )));
    }
    if t_at.path.len() != 1 {
        return Err(Problem::bad(format!(
            "shape {target} is inside a group: a callout points at a shape of the page's top level, so tie it to the group"
        )));
    }
    if t_shape.kind == ShapeType::Guide {
        return Err(Problem::bad(format!("shape {target} is a guide: a callout cannot point at one")));
    }
    // A circle of callouts, each reading the pin of the other, would be a loop in the recalculation: walk up from the target through the shapes it points at.
    let mut at = target;
    let mut seen: HashSet<u32> = HashSet::new();
    for _ in 0..MAX_CHAIN {
        if at == callout {
            return Err(Problem::bad(format!(
                "shape {target} is a callout of callout {callout} (or points at it through other callouts): the tie would make a circle"
            )));
        }
        if !seen.insert(at) {
            break;
        }
        let Some(next) = doc
            .find_shape(Owner::Page(page), at)
            .and_then(|r| doc.shape(&r))
            .and_then(|s| Ties::of_shape(s))
            .and_then(|t| t.targets(TARGET).first().copied())
        else {
            break;
        };
        at = next;
    }
    Ok((c_at, t_at))
}

/// The writes that tie `callout` to `target`: the callout's `Relationships` points at the target and the target's names the callout, a callout the target was tied to before loses it, and a callout DiaCraft
/// made has formulas for the end of its leader.
fn tie_writes(doc: &Document, page: u32, callout: u32, target: u32) -> Result<Vec<(SheetRef, CellAddr, CellEdit)>, Problem> {
    let (c_at, t_at) = check_tie(doc, page, callout, target)?;
    tie_writes_for(doc, page, (callout, &c_at), (target, &t_at))
}

/// [`tie_writes`] for a callout and a target that are found already, and checked: a caller that makes many callouts finds their targets in one walk of the page and knows the places of the callouts it has
/// just put at the end of it, so that no tie searches the page.
fn tie_writes_for(
    doc: &Document,
    page: u32,
    (callout, c_at): (u32, &ShapeRef),
    (target, t_at): (u32, &ShapeRef),
) -> Result<Vec<(SheetRef, CellAddr, CellEdit)>, Problem> {
    let reader = Reader::new(doc);
    let (c_sheet, t_sheet) = (SheetRef::Shape(c_at.clone()), SheetRef::Shape(t_at.clone()));
    let mut c_ties = Ties::of_sheet(&reader, &c_sheet);
    let mut t_ties = Ties::of_sheet(&reader, &t_sheet);
    if !t_ties.targets(CALLOUTS).contains(&callout) && t_ties.count(CALLOUTS) >= MAX_CALLOUTS_PER_SHAPE {
        return Err(Problem::failed(format!("a shape has at most {MAX_CALLOUTS_PER_SHAPE} callouts")));
    }
    c_ties.check_rewritable(callout)?;
    t_ties.check_rewritable(target)?;
    let before = c_ties.targets(TARGET);
    c_ties.clear(TARGET);
    c_ties.add(TARGET, target);
    t_ties.add(CALLOUTS, callout);
    let mut writes = vec![c_ties.write(c_sheet.clone()), t_ties.write(t_sheet)];
    let others: Vec<u32> = before.into_iter().filter(|old| *old != target).collect();
    if !others.is_empty() {
        let wanted: HashSet<u32> = others.iter().copied().collect();
        let found = scan(doc, page, &wanted)?;
        for old in others {
            if let Some(at) = found.found.get(&old) {
                let sheet = SheetRef::Shape(at.clone());
                let mut ties = Ties::of_sheet(&reader, &sheet);
                if ties.remove(CALLOUTS, callout) {
                    ties.check_rewritable(old)?;
                    writes.push(ties.write(sheet));
                }
            }
        }
    }
    if doc.shape(c_at).is_some_and(|s| holds_tip(doc, c_at, s)) {
        for (name, cell) in tied_tip_cells() {
            writes.push((c_sheet.clone(), tip_addr(name), CellEdit::Cell(cell)));
        }
    }
    Ok(writes)
}

/// Ties callout `callout` to the shape `target`. The caller recalculates the page (`settle`).
pub fn tie(doc: &mut Document, page: u32, callout: u32, target: u32) -> Result<(), Problem> {
    let writes = tie_writes(doc, page, callout, target)?;
    write_cells(doc, writes)
}

/// Ties a callout to nothing. The end of its leader is where it is now in the callout's own frame, or at (`x`, `y`) on the page when they are given (the page's drawing units). → whether anything changed:
/// a callout tied to nothing, and given no place, is as it was.
pub fn untie(doc: &mut Document, page: u32, callout: u32, at: Option<P>) -> Result<bool, Problem> {
    let c_at = require_shape(doc, page, callout)?;
    let c_shape = doc.shape(&c_at).ok_or_else(|| Problem::failed("the shape went away"))?;
    if !is_callout(doc, &c_at, c_shape) {
        return Err(Problem::bad(format!("shape {callout} is not a callout (its User.msvStructureType is not Callout)")));
    }
    if let Some((x, y)) = at {
        checked("x", x)?;
        checked("y", y)?;
        if at.is_some() && c_at.path.len() != 1 {
            return Err(Problem::bad(format!("callout {callout} is inside a group: its end is put at a place on the page only from the top level")));
        }
    }
    let ours = holds_tip(doc, &c_at, c_shape);
    if at.is_some() && !ours {
        return Err(Problem::bad(format!("callout {callout} is not one DiaCraft made: it has no end of its leader to put at a place")));
    }
    let reader = Reader::new(doc);
    let c_sheet = SheetRef::Shape(c_at.clone());
    let mut c_ties = Ties::of_sheet(&reader, &c_sheet);
    let targets = c_ties.targets(TARGET);
    if targets.is_empty() && at.is_none() {
        return Ok(false);
    }
    c_ties.check_rewritable(callout)?;
    c_ties.clear(TARGET);
    let mut writes = Vec::new();
    if !targets.is_empty() || !c_ties.calls.is_empty() {
        writes.push(c_ties.write(c_sheet.clone()));
    }
    if ours {
        let (x, y) = match at {
            Some(place) => reader.pose(&c_sheet).down(place),
            None => (reader.addr_number(&c_sheet, &tip_addr("X")), reader.addr_number(&c_sheet, &tip_addr("Y"))),
        };
        for (name, cell) in free_tip_cells((x, y)) {
            writes.push((c_sheet.clone(), tip_addr(name), CellEdit::Cell(cell)));
        }
    }
    let wanted: HashSet<u32> = targets.iter().copied().collect();
    let found = scan(doc, page, &wanted)?;
    for old in targets {
        if let Some(t_at) = found.found.get(&old) {
            let sheet = SheetRef::Shape(t_at.clone());
            let mut ties = Ties::of_sheet(&reader, &sheet);
            if ties.remove(CALLOUTS, callout) {
                ties.check_rewritable(old)?;
                writes.push(ties.write(sheet));
            }
        }
    }
    write_cells(doc, writes)?;
    Ok(true)
}

/// Adds one callout of `style` for each shape of `targets`, or one tied to nothing at `at` when there are none (the page's drawing units; the middle of the page when `at` is `None`). A callout for a shape
/// is up and to the right of it, or below or to the left when the page has no room there, with its leader's end at the shape's edge nearest it. Their `ID`s are above `above` as well as above every `ID` on
/// the page (the session's high-water mark). The caller puts them on the page's theme and layers and recalculates.
pub(crate) fn add_callouts(
    doc: &mut Document,
    page: u32,
    style: &CalloutStyle,
    targets: &[u32],
    at: Option<P>,
    text: &str,
    above: u32,
) -> Result<Vec<Added>, Problem> {
    require_page(doc, page)?;
    super::text_edit::check_text(text)?;
    if let Some((x, y)) = at {
        checked("x", x)?;
        checked("y", y)?;
    }
    let (highest, count) = super::shapes::page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let wanted = targets.len().max(1);
    let members = u32::try_from(style.members()).map_err(|_| Problem::failed("a callout holds too many shapes"))?;
    add_phases::check_room(style, count, wanted)?;
    let k = super::units_per_inch(doc, page);
    let tile = add_phases::tile(doc, page, style, k, members);
    let (plans, target_ats) = add_phases::plan(doc, page, style, targets, at, &tile)?;
    let first = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    let base = add_phases::base(doc, page);
    let added = add_phases::add_shapes(doc, page, style, text, &plans, first, &tile)?;
    add_phases::tie(doc, page, &added, &target_ats, base)?;
    Ok(added)
}

// ---- what follows a move ----------------------------------------------------------------------------------------------------

/// Calls `f` with the shape and each shape inside it. Iterative; `visits` is what the call may still look at, and the walk is refused in words past it.
fn each_in<'a>(shape: &'a Shape, visits: &mut usize, mut f: impl FnMut(&'a Shape) -> Result<(), Problem>) -> Result<(), Problem> {
    let mut stack: Vec<&'a Shape> = vec![shape];
    while let Some(current) = stack.pop() {
        if *visits == 0 {
            return Err(Problem::failed(format!("the callouts of the shapes cannot be found: they reach more than {MAX_SHAPES_PER_PAGE} shapes")));
        }
        *visits -= 1;
        f(current)?;
        stack.extend(current.children.iter().rev().map(|c| &**c));
    }
    Ok(())
}

/// The `ID`s of the shape and of everything inside it, and the callouts that the `Relationships` of each of them names.
fn subtree_callouts(shape: &Shape, visits: &mut usize, ids: &mut HashSet<u32>, callouts: &mut Vec<u32>) -> Result<(), Problem> {
    subtree_links(shape, visits, ids, callouts, |s, t| callouts_named(s.id, t))
}

/// The `ID`s of the shape and of everything inside it, and what `link` says goes along with each of them.
fn subtree_links(
    shape: &Shape,
    visits: &mut usize,
    ids: &mut HashSet<u32>,
    out: &mut Vec<u32>,
    link: impl Fn(&Shape, &Ties) -> Result<Vec<u32>, Problem>,
) -> Result<(), Problem> {
    each_in(shape, visits, |s| {
        ids.insert(s.id);
        if let Some(t) = Ties::of_shape(s) {
            out.extend(link(s, &t)?);
        }
        Ok(())
    })
}

/// The callouts a shape's ties name. A shape has at most [`MAX_CALLOUTS_PER_SHAPE`], and a file that names more is refused in words when its shape is moved, copied or deleted: each callout is another shape to
/// find on the page.
fn callouts_named(id: u32, ties: &Ties) -> Result<Vec<u32>, Problem> {
    ties.check_rewritable(id)?;
    let named = ties.targets(CALLOUTS);
    if named.len() > MAX_CALLOUTS_PER_SHAPE {
        return Err(Problem::failed(format!(
            "shape {id} names {} callouts, more than the {MAX_CALLOUTS_PER_SHAPE} a shape has: take some of them away (callout.detach) before moving, copying or deleting it",
            named.len()
        )));
    }
    Ok(named)
}

/// What goes along with a shape that is moved: its callouts and, when it is a container, its members and its list's items (**one walk for both**, so a callout tied to a member follows
/// the container too and no shape is looked at twice). The members are those of a plain list of ties ([`Ties::lists_members`]: a formula with anything else in it is not read as a container's), at most
/// what a formula is read as naming ([`MAX_TIE_MARKS`]), and all that follow one edit are bounded by [`MAX_FOLLOWING`]. A list's items are the ones tied both ways, as the layout reads them:
/// a name the list does not get back is no item and stays where it is.
fn follows(doc: &Document, page: u32, shape: &Shape, ties: &Ties) -> Result<Vec<u32>, Problem> {
    let id = shape.id;
    let mut named = callouts_named(id, ties)?;
    if ties.holds_parts() {
        // A container's members, and a list's (a frame that moves takes its lists, and a list takes its lanes). A list's items are read again only where it names any: a container
        // with none costs no more than it did.
        named.extend(ties.ids(MEMBERS).into_iter().filter(|m| *m != id));
        if ties.has_code(LIST_MEMBERS) {
            named.extend(super::container::list_items(doc, page, id)?);
        }
    }
    Ok(named)
}

/// The shapes that go along with `shape` when it is moved: its callouts and, if it is a container, its members and its list's items, as [`followers`] finds them, for one shape and with no walk of the
/// page. A layout asks it of every shape it would move, to leave out the ones that move with another (`relayout/scope.rs`).
pub(crate) fn follow_of(doc: &Document, page: u32, shape: &Shape) -> Result<Vec<u32>, Problem> {
    match Ties::of_shape(shape) {
        Some(ties) => follows(doc, page, shape, &ties),
        None => Ok(Vec::new()),
    }
}

/// The shapes of `found` (each with its place), the outermost only, in document order: a shape inside another of them is reached from it. A shape's members follow it directly in document order, so the last
/// shape kept is the only one that can hold the next.
fn outermost_of(mut found: Vec<(u32, ShapeRef)>) -> Vec<(u32, ShapeRef)> {
    found.shared_sort_by(|a, b| a.1.path.cmp(&b.1.path));
    let mut kept: Vec<(u32, ShapeRef)> = Vec::with_capacity(found.len());
    for (id, at) in found {
        if kept.last().is_some_and(|(_, last)| at.path.len() > last.path.len() && at.path.starts_with(&last.path)) {
            continue;
        }
        kept.push((id, at));
    }
    kept
}

/// Where the shapes `ids` are on a page: a search for each of a few, one walk of the page for more (a search walks the page from its top, so many of them would cost the product).
fn found_in(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    if ids.len() <= 8 {
        return Ok(ids.iter().filter_map(|id| doc.find_shape(Owner::Page(page), *id).map(|at| (*id, at))).collect());
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    Ok(scan(doc, page, &wanted)?.found.into_iter().collect())
}

/// The callouts that follow the shapes moved, each with where it is and the distance of the shape it follows (the page's drawing units): the callouts tied to a shape moved or to a shape inside one, and
/// theirs, but not a callout that moves already (named, or inside a shape that is). `moved` are the shapes named, **each with where it is**, which the caller has found already: a callout is found with the
/// one walk of the page that every round of callouts costs, never by a search from the top of the page for each (a shape a file ties thousands of callouts to would cost a walk each). A shape inside a
/// shape moved that is moved itself is carried by both, and its callouts go by the sum. Empty, with no walk of the page, when none of the shapes holds a tie to a callout. Each shape is looked at once,
/// whatever the nesting.
pub(crate) fn followers(doc: &Document, page: u32, moved: &[(u32, ShapeRef, P)]) -> Result<Vec<(u32, ShapeRef, P)>, Problem> {
    followers_leaving(doc, page, moved, &HashSet::new())
}

/// [`followers`] that passes over the shapes `left` (a move leaves them where they are, `shapes::move_shapes_leaving`): none of them is among the followers, and
/// what follows them is not followed through them (it follows still when another shape that moves leads to it).
pub(crate) fn followers_leaving(
    doc: &Document,
    page: u32,
    moved: &[(u32, ShapeRef, P)],
    left: &HashSet<u32>,
) -> Result<Vec<(u32, ShapeRef, P)>, Problem> {
    // A shape named twice moves twice.
    let mut named: HashMap<u32, P> = HashMap::with_capacity(moved.len());
    for (id, _, d) in moved {
        let total = named.entry(*id).or_insert((0.0, 0.0));
        *total = (total.0 + d.0, total.1 + d.1);
    }
    let mut first: HashSet<u32> = HashSet::with_capacity(moved.len());
    let roots = outermost_of(moved.iter().filter(|(id, _, _)| first.insert(*id)).map(|(id, at, _)| (*id, at.clone())).collect());
    let mut visits = MAX_SHAPES_PER_PAGE;
    let mut inside: HashSet<u32> = HashSet::new();
    let mut wanted: Vec<(u32, P)> = Vec::new();
    let mut queued: HashSet<u32> = HashSet::new();
    for (_, at) in &roots {
        let Some(root) = doc.shape(at) else { continue };
        // Depth first, each shape with the distance it has gone: the sum of the shapes moved on the way down to it and itself.
        let mut stack: Vec<(&Shape, P)> = vec![(root, (0.0, 0.0))];
        while let Some((shape, carried)) = stack.pop() {
            if visits == 0 {
                return Err(Problem::failed(format!(
                    "the callouts of the shapes cannot be found: they reach more than {MAX_SHAPES_PER_PAGE} shapes"
                )));
            }
            visits -= 1;
            inside.insert(shape.id);
            let own = named.get(&shape.id).copied().unwrap_or((0.0, 0.0));
            let gone = (carried.0 + own.0, carried.1 + own.1);
            if let Some(ties) = Ties::of_shape(shape) {
                // A shape that a container holds, or a callout is tied to, is asked for once, whatever the number of the shapes that name it.
                wanted.extend(follows(doc, page, shape, &ties)?.into_iter().filter(|c| queued.insert(*c)).map(|c| (c, gone)));
            }
            stack.extend(shape.children.iter().rev().map(|c| (&**c, gone)));
        }
    }
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let mut out: Vec<(u32, ShapeRef, P)> = Vec::new();
    let mut seen: HashSet<u32> = inside;
    seen.extend(named.keys().copied());
    // Every shape of the page by its `ID`, made once, when a second round is needed (a container in a container, a callout of a callout): a walk of the page for each round would cost the depth of the nesting
    // times the page. Each round adds a shape not seen before, so the rounds end within [`MAX_FOLLOWING`].
    let mut every: Option<HashMap<u32, ShapeRef>> = None;
    for round in 0..=MAX_FOLLOWING {
        wanted.retain(|(c, _)| seen.insert(*c));
        if wanted.is_empty() {
            break;
        }
        if out.len().saturating_add(wanted.len()) > MAX_FOLLOWING {
            return Err(Problem::failed(format!("more than {MAX_FOLLOWING} callouts and members would follow the shapes moved")));
        }
        let first;
        let found: &HashMap<u32, ShapeRef> = if round == 0 {
            let ids: HashSet<u32> = wanted.iter().map(|(c, _)| *c).collect();
            first = scan(doc, page, &ids)?.found;
            &first
        } else {
            if every.is_none() {
                every = Some(scan_every(doc, page)?);
            }
            let Some(all) = every.as_ref() else { break };
            all
        };
        let mut next: Vec<(u32, P)> = Vec::new();
        for (c, d) in wanted {
            if left.contains(&c) {
                continue;
            }
            let Some(at) = found.get(&c) else { continue };
            let Some(shape) = doc.shape(at) else { continue };
            out.push((c, at.clone(), d));
            // What follows a callout or a member follows too: its callouts, and its members if it is a container.
            let (mut more, mut ignore) = (Vec::new(), HashSet::new());
            subtree_links(shape, &mut visits, &mut ignore, &mut more, |s, t| follows(doc, page, s, t))?;
            next.extend(more.into_iter().filter(|m| queued.insert(*m)).map(|m| (m, d)));
        }
        wanted = next;
    }
    // A shape on a locked layer is not moved by what it follows either: the move is refused in words that name the layer.
    let moving = out.iter().filter(|(_, _, d)| d.0 != 0.0 || d.1 != 0.0).filter_map(|(id, at, _)| doc.shape(at).map(|s| (*id, at.clone(), &**s)));
    super::layers::refuse_locked_followers(doc, page, moving, "moved")?;
    Ok(out)
}

/// The paths of `paths` that are not inside another of them, in document order.
fn outermost_paths(paths: impl Iterator<Item = Vec<u32>>) -> Vec<Vec<u32>> {
    let mut all: Vec<Vec<u32>> = paths.collect();
    all.sort();
    all.dedup();
    let mut kept: Vec<Vec<u32>> = Vec::with_capacity(all.len());
    for path in all {
        if kept.last().is_some_and(|last| path.len() > last.len() && path.starts_with(last)) {
            continue;
        }
        kept.push(path);
    }
    kept
}

/// The `ID`s of `shape` and of everything inside it, and the callouts that the `Relationships` of each of them names, but nothing of the shapes in `stays`, which are not shapes that go.
fn going_under(shape: &Shape, stays: &BTreeSet<u32>, visits: &mut usize, ids: &mut HashSet<u32>, callouts: &mut Vec<u32>) -> Result<(), Problem> {
    each_in(shape, visits, |s| {
        if stays.contains(&s.id) {
            return Ok(());
        }
        ids.insert(s.id);
        if let Some(t) = Ties::of_shape(s) {
            callouts.extend(callouts_named(s.id, &t)?);
        }
        Ok(())
    })
}

/// The shapes that the callouts at `paths` point at and that do not go (`now` holds the `ID`s that go, `stays` those that stay under `paths`), each with the `ID`s of the callouts that point at it.
fn pointed_at<'a>(
    doc: &Document,
    page: u32,
    paths: impl Iterator<Item = &'a Vec<u32>>,
    (now, stays): (&HashSet<u32>, &BTreeSet<u32>),
    visits: &mut usize,
) -> Result<HashMap<u32, Vec<u32>>, Problem> {
    let mut pointed: HashMap<u32, Vec<u32>> = HashMap::new();
    for path in outermost_paths(paths.cloned()) {
        let Some(shape) = doc.shape(&ShapeRef { owner: Owner::Page(page), path }) else { continue };
        each_in(shape, visits, |s| {
            if stays.contains(&s.id) {
                return Ok(());
            }
            if let Some(ties) = Ties::of_shape(s) {
                for target in ties.targets(TARGET) {
                    if !now.contains(&target) {
                        pointed.entry(target).or_default().push(s.id);
                    }
                }
            }
            Ok(())
        })?;
    }
    Ok(pointed)
}

/// The callouts that a delete of the shapes at `paths` (whose `ID`s, and those of everything inside them, are `gone`) takes along, and what the shapes that stay need to forget.
pub(crate) fn delete_extra(doc: &Document, page: u32, paths: &[Vec<u32>], gone: &BTreeSet<u32>) -> Result<DeleteExtra, Problem> {
    delete_extra_but(doc, page, paths, gone, &BTreeSet::new())
}

/// [`delete_extra`] where some of what is inside the shapes at `paths` stays: a shape in `stays` is not one that goes, wherever it stands under `paths`. The callouts tied to it do not go, it is not
/// taken as a callout that goes, and the shape it points at, if it is a callout, keeps its tie to it.
pub(crate) fn delete_extra_but(
    doc: &Document,
    page: u32,
    paths: &[Vec<u32>],
    gone: &BTreeSet<u32>,
    stays: &BTreeSet<u32>,
) -> Result<DeleteExtra, Problem> {
    let mut extra = DeleteExtra::default();
    let mut visits = MAX_SHAPES_PER_PAGE;
    let mut now: HashSet<u32> = gone.iter().copied().collect();
    let shape_at = |path: &Vec<u32>| doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.clone() });
    // The callouts of the shapes that go, then theirs. A shape named inside another that is named is reached from it: each is looked at once.
    let roots = outermost_paths(paths.iter().cloned());
    let mut frontier: Vec<u32> = Vec::new();
    for path in &roots {
        if let Some(shape) = shape_at(path) {
            going_under(shape, stays, &mut visits, &mut HashSet::new(), &mut frontier)?;
        }
    }
    let mut queued: HashSet<u32> = HashSet::new();
    for _ in 0..MAX_ROUNDS {
        frontier.retain(|c| !now.contains(c) && !stays.contains(c) && queued.insert(*c));
        if frontier.is_empty() {
            break;
        }
        if extra.paths.len().saturating_add(frontier.len()) > MAX_FOLLOWING {
            return Err(Problem::failed(format!("more than {MAX_FOLLOWING} callouts would go with the shapes deleted")));
        }
        let wanted: HashSet<u32> = frontier.iter().copied().collect();
        let found = scan(doc, page, &wanted)?;
        let mut next: Vec<u32> = Vec::new();
        for id in std::mem::take(&mut frontier) {
            let Some(at) = found.found.get(&id) else { continue };
            let Some(shape) = doc.shape(at) else { continue };
            extra.paths.push(at.path.clone());
            let mut inner = HashSet::new();
            going_under(shape, stays, &mut visits, &mut inner, &mut next)?;
            now.extend(inner);
        }
        frontier = next;
    }
    extra.gone = now.iter().copied().filter(|id| !gone.contains(id)).collect();
    // Each callout that goes points at a shape that may stay: that shape forgets it.
    let pointed = pointed_at(doc, page, paths.iter().chain(extra.paths.iter()), (&now, stays), &mut visits)?;
    if !pointed.is_empty() {
        let wanted: HashSet<u32> = pointed.keys().copied().collect();
        let found = scan(doc, page, &wanted)?;
        for (target, going) in pointed {
            let Some(at) = found.found.get(&target) else { continue };
            let Some(shape) = doc.shape(at) else { continue };
            let Some(mut ties) = Ties::of_shape(shape) else { continue };
            // One pass over the marks takes out every callout that goes, whatever their number.
            let going: HashSet<u32> = going.into_iter().collect();
            if ties.retain_sheets(CALLOUTS, |id| !going.contains(&id)) {
                ties.check_rewritable(shape.id)?;
                extra.writes.push(ties.write(SheetRef::Shape(at.clone())));
            }
        }
    }
    Ok(extra)
}

// ---- what a copy takes ------------------------------------------------------------------------------------------------------

/// The shapes to copy, with the callouts tied to them: the callouts of the shapes named, and of those, that are on the page's top level and not named, in document order.
pub(crate) fn with_callouts(doc: &Document, page: u32, shapes: Vec<(u32, ShapeRef)>) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let mut visits = MAX_SHAPES_PER_PAGE;
    let mut have: HashSet<u32> = shapes.iter().map(|(id, _)| *id).collect();
    let mut wanted: Vec<u32> = Vec::new();
    for (_, at) in &shapes {
        let Some(shape) = doc.shape(at) else { continue };
        subtree_callouts(shape, &mut visits, &mut HashSet::new(), &mut wanted)?;
    }
    if wanted.is_empty() {
        return Ok(shapes);
    }
    let mut out = shapes;
    for _ in 0..MAX_ROUNDS {
        wanted.retain(|c| have.insert(*c));
        if wanted.is_empty() {
            break;
        }
        if out.len().saturating_add(wanted.len()) > MAX_FOLLOWING {
            return Err(Problem::failed(format!("more than {MAX_FOLLOWING} callouts would be copied with the shapes")));
        }
        let ids: HashSet<u32> = wanted.iter().copied().collect();
        let found = scan(doc, page, &ids)?;
        let mut next = Vec::new();
        for id in wanted {
            let Some(at) = found.found.get(&id) else { continue };
            // A callout inside a group is not copied by itself: it goes with the group, or not at all.
            if at.path.len() != 1 {
                continue;
            }
            let Some(shape) = doc.shape(at) else { continue };
            out.push((id, at.clone()));
            subtree_callouts(shape, &mut visits, &mut HashSet::new(), &mut next)?;
        }
        wanted = next;
    }
    out.shared_sort_by(|a, b| a.1.path.cmp(&b.1.path));
    Ok(out)
}

/// The sheet of a copy of a shape whose copy of the shapes in `copied` (by `ID`) is made: the ties to callouts that are not copied are taken out of it, and a callout whose target is not copied is tied to
/// nothing, its leader's end where it was in its own frame. The sheet itself when it has no such tie. One pass over the marks of each call, whatever their number; a formula that
/// names more than [`MAX_TIE_MARKS`] shapes is refused in words (the copy would have to drop the rest).
pub(crate) fn cut_uncopied(id: u32, sheet: &Arc<Sheet>, copied: &HashMap<u32, u32>) -> Result<Arc<Sheet>, Problem> {
    let Some(cell) = sheet.cell("Relationships") else { return Ok(Arc::clone(sheet)) };
    let FormulaSlot::Local(formula) = &cell.formula else { return Ok(Arc::clone(sheet)) };
    let Ok(root) = &formula.ast else { return Ok(Arc::clone(sheet)) };
    let mut ties = Ties::from_expr(root);
    ties.check_rewritable(id)?;
    let mut changed = false;
    let mut freed = false;
    for code in [CALLOUTS, TARGET] {
        let any = ties.retain_sheets(code, |named| copied.contains_key(&named));
        changed |= any;
        freed |= any && code == TARGET;
    }
    if !changed {
        return Ok(Arc::clone(sheet));
    }
    let mut next = (**sheet).clone();
    if next.set_cell(&CellAddr::direct("Relationships"), Cell::with_formula(&ties.print(), Some(Value::from_text("0")))).is_err() {
        return Ok(Arc::clone(sheet));
    }
    if freed {
        let held = |name: &str| {
            let section = sheet.section(&SectionKey::new("Scratch", None))?;
            section.row(&RowKey::Ix(0))?.cells.get(name)?.value.as_ref()?.number()
        };
        if let (Some(x), Some(y)) = (held("X"), held("Y")) {
            for (name, cell) in free_tip_cells((x, y)) {
                if next.set_cell(&tip_addr(name), cell).is_err() {
                    return Ok(Arc::clone(sheet));
                }
            }
        }
    }
    Ok(Arc::new(next))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/callouts/tests.rs"]
mod tests;
