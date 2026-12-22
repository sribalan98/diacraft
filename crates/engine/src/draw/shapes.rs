//! Shapes: drop an instance of a master, move, resize, delete. (The text of a shape is `text_edit`.)

mod drop_phases;
pub(super) mod forget;
mod labels;
mod resize;

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, Value as Calc};
use diacraft_doc::{
    Cell, CellAddr, CellEdit, Document, FormulaSlot, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Shape, ShapeList, ShapeRef, ShapeType, SheetRef, Value,
};
use diacraft_sort::SharedSort as _;

use super::drop_scale::{self, Follow, Writes};
use super::jumps;
use super::move_lock::MoveLock;
use super::read::{Pose, Reader};
use super::route::P;
use super::scan;
use super::settle::settle;
use super::{Problem, Which, checked, page_mut, require_page, require_shape, shape_mut, walkglue, write_cells, write_length};
use crate::stencil::{self, MasterSpec};
use resize::{Asker, Rect};

/// The cells of a connector's frame and text block that a link whose master holds them itself takes from its master.
const LINK_FRAME: [&str; 13] =
    ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtWidth", "TxtHeight"];

/// The five routed dynamic connector masters whose drop keeps the master's fill cell: an instance of one takes `FillPattern` from its master and
/// holds no cell of its own. The masters keep `FillPattern` 1 and their identities; a routed connector's geometry holds `NoFill` 1, so the page draws the same. Every other master keeps the drop
/// rule's No Fill.
const KEEPS_THE_MASTERS_FILL: [&str; 5] = [
    "brainstorming.dynamic-connector",
    "marketing.dynamic-connector",
    "gantt.dynamic-connector",
    "pert.dynamic-connector",
    "timeline.dynamic-connector",
];

/// The most connectors a delete takes along with the shapes it names: as many as a command takes shape `ID`s, so that what a call takes out stays as small as what a call
/// could name. A shape with more connectors glued to it is refused in words (the connectors can be deleted first, or left with `connectors: false`).
const MAX_CONNECTORS_ALONG: usize = 4_096;

/// What a drop made.
#[derive(Debug, Clone, PartialEq)]
pub struct DropInfo {
    /// The new shape's `ID` on the page.
    pub id: u32,
    /// The master's `ID` in the document.
    pub master: u32,
    pub name: String,
    /// The size the instance has: the master's, or beyond the range of eight of the page's drawing scale the master's times the ratio (`drop_scale.rs`).
    pub width: f64,
    pub height: f64,
    /// The ratio written as `DropOnPageScale` when the master was dropped beyond the range of eight; `None` when nothing was written.
    pub drop_scale: Option<f64>,
    /// Words for a ratio of scales that could not be used, when it could not (the master was dropped at its own size).
    pub note: Option<String>,
    /// Whether the master is page-sized (`page_sized.rs`): the shape then has the page's size and stands on its middle, whatever the place of the drop.
    pub page_sized: bool,
}

/// What a move a person asks for did ([`move_shapes_leaving`]): how many of the shapes named moved, and the shapes that follow them that were left where they were, each with the
/// first cell of its move that a `GUARD` protects.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct ShapesMoved {
    pub moved: usize,
    pub left: Vec<(u32, &'static str)>,
    /// The shapes named that their `LockMoveX` or `LockMoveY` held on an axis the move asked for (`move_lock.rs`).
    pub locked: Vec<super::move_lock::Held>,
}

/// What [`resize_cells`] wrote: where the shape is, whether it is a group (its members are then not scaled: that is for [`resize_shape`]), its old size, and which sizes it keeps
/// (width, height: [`keeps`]).
pub(super) struct Resized {
    pub(super) at: ShapeRef,
    pub(super) group: bool,
    pub(super) old_size: (f64, f64),
    pub(super) kept: (bool, bool),
    /// For a person's resize: the size locks, when they changed the size from the one asked for.
    pub(super) held: Option<super::protect::SizeLocks>,
    /// The size the shape was given, the locks' if they changed it (a kept axis is read from `old_size`).
    pub(super) size: (f64, f64),
}

/// The highest `ID` on a page, nested shapes counted, and how many shapes it holds, no deeper than the model allows. Asked of the index of the page's chunks that the session keeps
/// ([`super::page_index`]), so that a drop reads the chunks an edit replaced and not the whole list.
pub(crate) fn page_stats(doc: &Document, page: u32) -> Option<(u32, usize)> {
    let top = &doc.page(page)?.shapes;
    Some(super::page_index::ask(|index| index.stats(top)))
}

/// The `ID`s of a shape and everything inside it.
pub(super) fn subtree_ids(shape: &Shape) -> Vec<u32> {
    let mut out = vec![shape.id];
    let mut stack: Vec<(&ShapeList, usize)> = vec![(&shape.children, 1)];
    while let Some((list, depth)) = stack.pop() {
        for member in list.iter() {
            crate::tally::draw::subtree_node();
            out.push(member.id);
            if depth < MAX_SHAPE_DEPTH && !member.children.is_empty() {
                stack.push((&member.children, depth + 1));
            }
        }
    }
    out
}

/// Drops an instance of `spec` centred at (`x`, `y`) on a page: the master is copied into the document if it is not there, and the
/// instance holds only its pin (what an instance can inherit it does not copy). Nothing needs recalculating: the
/// instance has the master's size, so every inherited result is the master's own. The new shape's `ID` is the highest on the page plus 1; a
/// caller that keeps the `ID`s it has given (the session does) uses [`drop_shape_above`].
pub fn drop_shape(doc: &mut Document, page: u32, spec: &MasterSpec, x: f64, y: f64) -> Result<DropInfo, Problem> {
    drop_shape_above(doc, page, spec, x, y, 0)
}

/// [`drop_shape`] with an `ID` above `above` as well as above every `ID` on the page: the highest `ID` the caller has given on the page
/// or that its baseline file holds (the session's **high-water mark**, `Session::id_floor`). An `ID` that was a shape's is then never a
/// new shape's, though the shape is gone: a formula that named it does not name the new one, and the writer does not meet a new shape where
/// the file had a picture.
pub fn drop_shape_above(doc: &mut Document, page: u32, spec: &MasterSpec, x: f64, y: f64, above: u32) -> Result<DropInfo, Problem> {
    drop_shape_following(doc, page, spec, (x, y), above, Follow::Page)
}

/// [`drop_shape_above`] that says whether the drop follows the page's drawing scale (`drop_scale.rs`): a master of another scale than the page's is scaled when it is dropped
/// beyond the range of eight ([`Follow::Page`], every drop), and not by Change Shape's trial instance ([`Follow::Never`]), which is not a drop on a page.
pub(crate) fn drop_shape_following(
    doc: &mut Document,
    page: u32,
    spec: &MasterSpec,
    at: (f64, f64),
    above: u32,
    follow: Follow,
) -> Result<DropInfo, Problem> {
    drop_shape_from(doc, page, spec, at, above, follow, None)
}

/// [`drop_shape_following`] for a drop from the stencil `stencil` (the master's home when `None`). A drop on a page (not Change Shape's trial) puts the new shape on the layers
/// the master names there (`MasterSpec::layers_in`), in the same edit ([`super::layers::join_named`]); a layer passed over is said in the answer's note. A drop on a page of a page-sized master
/// stands it on the page ([`super::page_sized::stand`]).
pub(crate) fn drop_shape_from(
    doc: &mut Document,
    page: u32,
    spec: &MasterSpec,
    at: (f64, f64),
    above: u32,
    follow: Follow,
    stencil: Option<&str>,
) -> Result<DropInfo, Problem> {
    let mut info = place_shape(doc, page, spec, at, above, follow)?;
    if follow == Follow::Page {
        let passed = super::layers::join_named(doc, page, info.id, &spec.layers_in(stencil))?;
        stencil::join_page_data(doc, page, spec.page_data());
        super::page_sized::stand(doc, page, &mut info)?;
        // A component of a process diagram takes its tag's number.
        super::component_tags::arrive(doc, page, &[info.id])?;
        if !passed.is_empty() {
            let passed = passed.join("; ");
            info.note = Some(info.note.map_or_else(|| passed.clone(), |note| format!("{note}; {passed}")));
        }
    }
    Ok(info)
}

/// The span, across and up, of the ends a one-dimensional master's own shape holds, where it is not a plain line to the right: `None` for such a line (its length is the master's width) and
/// for a master whose shape holds no usable ends.
fn master_span(doc: &Document, master: u32) -> Option<(f64, f64)> {
    let shape = doc.master(master)?.shapes.get(0)?;
    let end = |name: &str| shape.sheet.cell(name)?.value.as_ref()?.number().filter(|n| n.is_finite());
    let (across, up) = (end("EndX")? - end("BeginX")?, end("EndY")? - end("BeginY")?);
    (up != 0.0 || across < 0.0).then_some((across, up))
}

/// Makes the instance of [`drop_shape_from`], whatever kind of master it is.
fn place_shape(doc: &mut Document, page: u32, spec: &MasterSpec, (x, y): (f64, f64), above: u32, follow: Follow) -> Result<DropInfo, Problem> {
    // A hidden pattern master is a fill or line pattern only, never a shape of the page (ours; the garden tiles): it is applied by `format.shape`.
    if spec.is_hidden()
        && let Some(pattern) = spec.pattern()
    {
        let key = if pattern.word() == "line" { "line_pattern_master" } else { "fill_pattern_master" };
        return Err(Problem::bad(format!("{} is a {} pattern, not a shape: give its id to format.shape as {key}", spec.name, pattern.word())));
    }
    let (x, y) = (checked("x", x)?, checked("y", y)?);
    require_page(doc, page)?;
    if spec.is_connector() {
        return drop_connector(doc, page, spec, (x, y), above, follow);
    }
    // A group master (or one whose family's finisher gives it members) is dropped with a member for each member of the master, as a stencil file's group master is (`stencil/store/instance.rs`).
    if stencil::drops_as_group(spec, stencil::Units::of_page(doc, page)) {
        return stencil::drop_group_master(doc, page, spec, (x, y), above, follow);
    }
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count >= MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let id = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    // A master with a US and a metric size is the one of the units of the page it is dropped on.
    let units = stencil::Units::of_page(doc, page);
    let master = stencil::ensure_master_in(doc, spec, units)?;
    let mut shape = Shape::new(id);
    // The first instance on the page is the master's name alone (`names.rs`).
    let name = super::names::instance_name(doc, page, spec.name, id, None);
    super::names::set_name(&mut shape, Arc::clone(&name));
    shape.kind = ShapeType::Shape;
    shape.master = Some(master);
    let mut sheet = diacraft_doc::Sheet::default();
    for (cell, value) in [("PinX", x), ("PinY", y)] {
        sheet.cells.insert(diacraft_doc::CellName::new(cell), Cell::constant(Value::from_text(&stencil::number_text(value))).with_unit("IN"));
    }
    // A position of the Organization Chart Shapes keeps the text that shows its name and title (the shown form of a field lives in the text that holds it) and its marker.
    if let Some((text, marker)) = stencil::hooks::dressing(spec) {
        sheet.sections.push(Arc::new(marker));
        shape.text = Some(Arc::new(text));
    } else if let Some(text) = stencil::hooks::dropped_text(spec) {
        // A master whose text holds fields (`Dress`): the shown form of a field lives in the text that holds it.
        shape.text = Some(Arc::new(text));
    } else {
        // A text a family's finisher gave its master (a callout's placeholder) is the shape's own too, for the same reason.
        shape.text = master_text(doc, master);
    }
    // Beyond the range of eight of the page's drawing scale the instance keeps the master's size on paper (`drop_scale.rs`): its `DropOnPageScale`, `Width` and `Height`.
    let writes = Writes::of_shape(doc, page, master, follow);
    writes.put(&mut sheet);
    shape.sheet = Arc::new(sheet);
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(shape));
    let (mut width, mut height) = spec.size_in(units);
    if writes.factor.is_some() {
        // What reads the cells written is worked out again, and the pin is put where the new box has its middle at the drop point.
        drop_scale::settle(doc, page, id, Some((x, y)), &writes.names())?;
        let at = super::require_shape_indexed(doc, page, id)?;
        let reader = Reader::new(doc);
        let sheet = SheetRef::Shape(at);
        (width, height) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    }
    Ok(DropInfo { id, master, name: name.to_string(), width, height, drop_scale: writes.factor, note: writes.note, page_sized: false })
}

/// The text of the master `master`'s own shape.
fn master_text(doc: &Document, master: u32) -> Option<Arc<diacraft_doc::Text>> {
    doc.master(master)?.shapes.get(0)?.text.clone()
}

/// What a one-dimensional master's own cells say of a drop (ours), for a master whose ends span a vector that is not a plain line to the right (slanted,
/// upright or leftward) or whose frame reads its ends: the vector from its begin to its end, and whether the frame reads them. `None` for any other, which drops level, its length apart, with
/// the connector tool's frame.
fn own_link(doc: &Document, master: u32) -> Option<((f64, f64), bool)> {
    let shape = doc.master(master)?.shapes.get(0)?;
    let number = |name: &str| shape.sheet.cell(name)?.value.as_ref()?.number();
    let vector = (number("EndX")? - number("BeginX")?, number("EndY")? - number("BeginY")?);
    let follows = shape.sheet.cell("PinX").and_then(|c| c.formula.text()).is_some_and(|f| f.contains("BeginX") || f.contains("EndX"));
    (follows || vector.1 != 0.0 || vector.0 < 0.0).then_some((vector, follows))
}

/// Drops a one-dimensional master: its ends are the master's length apart, centred on (`x`, `y`) and level, or the master's own vector apart where its cells span one.
/// **The instance inherits the master's look** (its line ends, pattern, weight and route): the arrowhead the connector tool writes on a connector of its own is taken out,
/// so that the master's cells are what draws. A connector master is routed as any connector is. **A `Fixed1D` master is not routed**: it has no route marker and none of the route's own
/// geometry, so its geometry is the master's, stretched along the line as its ends move, and the master's `ShapeRouteStyle` 16 keeps a reroute from laying a path over it. One
/// whose frame reads its ends keeps that frame, text block and all. One whose master's shape is a group lists a member for each member of it (**GEN-1D-2**).
fn drop_connector(doc: &mut Document, page: u32, spec: &MasterSpec, xy: (f64, f64), above: u32, follow: Follow) -> Result<DropInfo, Problem> {
    let opened = drop_phases::master_of(doc, page, spec)?;
    let ends = drop_phases::ends(doc, page, spec, &opened, xy, above, follow)?;
    let mut state = drop_phases::Drop {
        doc,
        page,
        spec,
        above,
        master: opened.master,
        height: opened.height,
        keeps_frame: ends.keeps_frame,
        scaling: ends.scaling,
        half: ends.half,
        before: ends.before,
        info_id: ends.info_id,
        at: ends.at,
        master_says_no_fill: ends.master_says_no_fill,
        own_text: ends.own_text,
    };
    let name = drop_phases::name(&mut state)?;
    drop_phases::text(&mut state)?;
    drop_phases::links(&mut state)?;
    drop_phases::splittable(&mut state)?;
    drop_phases::fill(&mut state)?;
    drop_phases::frame(&mut state)?;
    drop_phases::readers(&mut state)?;
    drop_phases::factor(&mut state, &name)
}

/// Writes on the new instance `id` of `spec` what differs for it in the stencil `stencil` (`stencil/model/family.rs`): the cells the membership gives the instance, worked out with the
/// rest of the edit. → the size the instance has then, or `None` where nothing differs.
pub(crate) fn apply_membership(doc: &mut Document, page: u32, id: u32, stencil: &str, spec: &MasterSpec) -> Result<Option<(f64, f64)>, Problem> {
    let Some(change) = stencil::hooks::member_change(stencil, spec) else { return Ok(None) };
    let units = stencil::Units::of_page(doc, page);
    let before = doc.clone();
    let at = require_shape(doc, page, id)?;
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the new shape went away"))?;
    change(spec, units, shape);
    settle(doc, &before, page, &[id], &[])?;
    let at = require_shape(doc, page, id)?;
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at);
    Ok(Some((reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))))
}

/// Moves shapes by (`dx`, `dy`). A shape moves by its pin; a one-dimensional shape (a connector) moves its ends that are not glued, and
/// the glued ones stay where their targets hold them (**MOVE-1D**, ours: moving a glued end would break the glue). Connectors glued
/// to a moved shape follow by their formulas and are rerouted.
///
/// (`dx`, `dy`) is a distance on the page. A member of a group has its pin in the group's frame, which is the page's only for a group that is
/// not turned or flipped, so the distance is carried into the frame of the shape's parent first.
///
/// → how many of the shapes named moved: a connector whose two ends are glued has no end of its own to move (it follows its shapes), and when
/// nothing moves the document is not touched, so that the caller can leave it as it was.
pub fn move_shapes(doc: &mut Document, page: u32, ids: &[u32], dx: f64, dy: f64) -> Result<usize, Problem> {
    let (dx, dy) = (checked("dx", dx)?, checked("dy", dy)?);
    let ids: BTreeSet<u32> = ids.iter().copied().collect();
    let moves: Vec<(u32, P)> = ids.into_iter().map(|id| (id, (dx, dy))).collect();
    move_each(doc, page, &moves)
}

/// [`move_shapes`] for a move a person asks for (`shape.move`), **which leaves a follower whose move a `GUARD` refuses**: a shape that
/// follows the shapes moved (a member of a container moved, or a callout tied to a shape moved) is moved by writing its pin, or the ends of a one-dimensional shape that are not
/// glued (MOVE-1D), and one of whose cells a `GUARD` protects is left where it is, with what follows only it, and named in the answer, where [`move_shapes`] refuses the whole move;
/// the shapes named and every other follower move. A shape named whose own cell is guarded still refuses the move, and so does a follower on a locked layer, in the words that
/// name its layer.
pub(crate) fn move_shapes_leaving(doc: &mut Document, page: u32, ids: &[u32], dx: f64, dy: f64) -> Result<ShapesMoved, Problem> {
    let (dx, dy) = (checked("dx", dx)?, checked("dy", dy)?);
    let ids: BTreeSet<u32> = ids.iter().copied().collect();
    // Found in one walk of the page, where a search for each walks the page from its top for each; the lowest `ID` missing is refused.
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let mut paths: Vec<(u32, ShapeRef, P)> = Vec::with_capacity(ids.len());
    for id in ids {
        paths.push((id, named.require(id)?, (dx, dy)));
    }
    // A data graphic that stands below a shape moved with it follows by its formulas: it is not moved as well.
    super::data_graphic::drop_followers(doc, &mut paths);
    // A shape named goes no further than its move locks let it, and what follows it goes where it went.
    let (locks, locked) = super::move_lock::hold_named(doc, &mut paths);
    let mut follow = super::callouts::followers(doc, page, &paths)?;
    let left = guarded_followers(doc, page, &follow);
    if !left.is_empty() {
        // The walk again, passing over the shapes left: what follows only them stays with them. It reaches no shape the first did not, so none of these is guarded (a write
        // that a guard still refused would refuse the move in words, never leave it half made).
        let passed: HashSet<u32> = left.iter().map(|(id, _)| *id).collect();
        follow = super::callouts::followers_leaving(doc, page, &paths, &passed)?;
    }
    let named = paths.len();
    paths.extend(follow);
    let moved = move_planned_locked(doc, page, &paths, named, &locks)?;
    Ok(ShapesMoved { moved, left, locked })
}

/// The followers `follow` (each with where it is) whose move a `GUARD` refuses, each with the first cell of its move that one protects: the cells [`write_moves`] would write.
fn guarded_followers(doc: &Document, page: u32, follow: &[(u32, ShapeRef, P)]) -> Vec<(u32, &'static str)> {
    let reader = Reader::new(doc);
    let mut out: Vec<(u32, &'static str)> = Vec::new();
    let mut looked: HashSet<u32> = HashSet::new();
    for (id, at, _) in follow {
        if !looked.insert(*id) {
            continue;
        }
        let sheet = SheetRef::Shape(at.clone());
        let guarded = |name: &str| {
            reader.resolver().resolve(&sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some_and(Cell::is_guarded))
        };
        if let Some(cell) = moved_cells(doc, page, &reader, *id, &sheet).into_iter().flat_map(|(x, y)| [x, y]).find(|name| guarded(name)) {
            out.push((*id, cell));
        }
    }
    out
}

/// The words of a move's answer for the followers it left: up to five named, each with its cell, and how many more. What was left and why come first, since the
/// window's status bar shows the start of a long note.
pub(crate) fn left_words(left: &[(u32, &'static str)]) -> Option<String> {
    const NAMED: usize = 5;
    match left {
        [] => None,
        [(id, cell)] => Some(format!(
            "shape {id} was left where it was: a GUARD protects its cell `{cell}`, which the move would write (it follows the shapes moved, as a member of a container or a callout)"
        )),
        _ => {
            let named: Vec<String> = left.iter().take(NAMED).map(|(id, cell)| format!("shape {id} (`{cell}`)")).collect();
            let more = left.len().saturating_sub(NAMED);
            let tail = if more > 0 { format!(", and {more} more") } else { String::new() };
            Some(format!(
                "{} shapes were left where they were: a GUARD protects a cell the move of each would write, {}{tail} (they follow the shapes moved, as members of a container or callouts)",
                left.len(),
                named.join(", ")
            ))
        }
    }
}

/// [`move_shapes`] with a distance of its own for each shape (`shape.align`): each `(id, (dx, dy))` moves that shape by that distance
/// on the page, by the same rules (**MOVE-1D**), and the document is recalculated and the connectors routed once. A shape
/// named twice moves twice.
pub(crate) fn move_each(doc: &mut Document, page: u32, moves: &[(u32, P)]) -> Result<usize, Problem> {
    move_each_with(doc, page, moves, false).map(|done| done.moved)
}

/// [`move_each`] for a move a person asks for (`shape.align`): a shape named goes no further than its move locks let it. → how many moved, and the shapes
/// the locks held.
pub(super) fn move_each_held(doc: &mut Document, page: u32, moves: &[(u32, P)]) -> Result<ShapesMoved, Problem> {
    move_each_with(doc, page, moves, true)
}

fn move_each_with(doc: &mut Document, page: u32, moves: &[(u32, P)], held: bool) -> Result<ShapesMoved, Problem> {
    // Found in one walk of the page, where a search for each walks the page from its top for each; each move is checked in its order.
    let named = scan::Named::of(doc, page, moves.iter().map(|(id, _)| *id))?;
    let mut paths: Vec<(u32, ShapeRef, P)> = Vec::with_capacity(moves.len());
    for (id, d) in moves {
        paths.push((*id, named.require(*id)?, (checked("dx", d.0)?, checked("dy", d.1)?)));
    }
    let (locks, locked) = if held { super::move_lock::hold_named(doc, &mut paths) } else { (Vec::new(), Vec::new()) };
    // The callouts tied to the shapes moved go with them, by the same distance (`callouts.rs`); they are not counted among the shapes moved. Their places come with them, found by the
    // one walk of the page that finding them costs, so none is searched for again.
    let follow = super::callouts::followers(doc, page, &paths)?;
    let named = paths.len();
    paths.extend(follow);
    let moved = move_planned_locked(doc, page, &paths, named, &locks)?;
    Ok(ShapesMoved { moved, left: Vec::new(), locked })
}

/// [`move_each`] for shapes found already, each with its place and its distance, and the first `named` of them counted in the answer.
pub(super) fn move_planned(doc: &mut Document, page: u32, paths: &[(u32, ShapeRef, P)], named: usize) -> Result<usize, Problem> {
    move_planned_locked(doc, page, paths, named, &[])
}

/// [`move_planned`] with the move locks of the first shapes (`locks`, in the order of `paths`, from `move_lock::hold_named`): a cell of an axis a lock holds is not written.
fn move_planned_locked(doc: &mut Document, page: u32, paths: &[(u32, ShapeRef, P)], named: usize, locks: &[MoveLock]) -> Result<usize, Problem> {
    let before = doc.clone();
    let (moved, written) = write_moves_counting(doc, page, paths, named, locks)?;
    if !written {
        return Ok(0);
    }
    let touched: Vec<u32> = paths.iter().map(|(id, _, _)| *id).collect::<BTreeSet<u32>>().into_iter().collect();
    settle(doc, &before, page, &touched, &[])?;
    Ok(moved)
}

/// Writes the cells that move the shapes `paths` (each with its place and its distance on the page, by the rules of **MOVE-1D**) and **nothing else**: the caller
/// settles the page (`draw::settle`) once for all it changed. → how many shapes were written.
pub(super) fn write_moves(doc: &mut Document, page: u32, paths: &[(u32, ShapeRef, P)]) -> Result<usize, Problem> {
    Ok(write_moves_counting(doc, page, paths, paths.len(), &[])?.0)
}

/// [`write_moves`], counting the first `named` shapes, and saying whether any cell was written. A shape that `locks` holds (by its place in `paths`) has the cells of a held
/// axis left as they are (the distance was held already, and a cell not written keeps its formula).
fn write_moves_counting(
    doc: &mut Document,
    page: u32,
    paths: &[(u32, ShapeRef, P)],
    named: usize,
    locks: &[MoveLock],
) -> Result<(usize, bool), Problem> {
    let mut plan: Vec<(SheetRef, &'static str, f64)> = Vec::new();
    let mut moved = 0_usize;
    {
        for (_, _, d) in paths {
            checked("dx", d.0)?;
            checked("dy", d.1)?;
        }
        let carried = labels::co_moved_labels(doc, page, paths)?;
        let reader = Reader::new(doc);
        for (k, (id, at, d)) in paths.iter().enumerate() {
            let sheet = SheetRef::Shape(at.clone());
            let lock = locks.get(k).copied().unwrap_or(MoveLock::NONE);
            let (dx, dy) = lock.hold(reader.vector_from_page(at, *d)).0;
            let planned = plan.len();
            // A move by nothing (a nudge of 0, an align that finds the shape in line) writes nothing: it would only put the numbers the cells hold in them again (and take a formula out
            // of them), and the shape is not counted among those moved.
            if dx == 0.0 && dy == 0.0 {
                continue;
            }
            if carried.contains(&k) {
                moved = moved.saturating_add(usize::from(k < named));
                continue;
            }
            for (x_cell, y_cell) in moved_cells(doc, page, &reader, *id, &sheet) {
                if !lock.x {
                    plan.push((sheet.clone(), x_cell, reader.number(&sheet, x_cell) + dx));
                }
                if !lock.y {
                    plan.push((sheet.clone(), y_cell, reader.number(&sheet, y_cell) + dy));
                }
            }
            if k < named {
                moved = moved.saturating_add(usize::from(plan.len() > planned));
            }
        }
    }
    if plan.is_empty() {
        return Ok((0, false));
    }
    for (sheet, name, value) in plan {
        write_length(doc, &sheet, name, checked(name, value)?)?;
    }
    Ok((moved, true))
}

/// The pairs of cells a move of the shape `id` (at `sheet`) writes, each moved by the distance on its axis: its pin, or for a one-dimensional shape the ends that are not glued
/// (**MOVE-1D**).
fn moved_cells(doc: &Document, page: u32, reader: &Reader<'_>, id: u32, sheet: &SheetRef) -> Vec<(&'static str, &'static str)> {
    if !reader.is_one_d(sheet) {
        return vec![("PinX", "PinY")];
    }
    let glued =
        |from_cell: &str| doc.page(page).is_some_and(|p| p.connects.iter().any(|c| c.from_sheet == id && c.from_cell.as_deref() == Some(from_cell)));
    [("BeginX", "BeginY"), ("EndX", "EndY")].into_iter().filter(|(x_cell, _)| !glued(x_cell)).collect()
}

/// Sets a shape's frame: its box is `width` by `height` with the corner at (0, 0) of its own frame at (`x`, `y`) on the page (ours;  it was, which refused a turned or flipped shape).
/// For a shape that is not turned or flipped that corner is the lower-left one, as it
/// was. For one that is, `width` and `height` are along the shape's own axes and the box keeps its turn and its flips: the pin follows so that the
/// corner lands there (the local pin is worked out again for the new size, so a pin at the middle stays at the middle, and the pin is carried
/// from the corner by the shape's turn and flips). A connector is refused, and a group is sized as a shape and its members follow (`draw/place/scale.rs`). (`x`, `y`) is a point
/// of the page; the pin of a member of a group is in the group's frame, so the point is carried into the frame of the shape's parent first, and a
/// member of a group that is turned or flipped is refused, since its box is not square to the page.
///
/// **A person's resize honours the size locks** (`draw/protect.rs` [`SizeLocks::size`](super::protect::SizeLocks::size)): a locked axis keeps
/// its length (its cell is not written) and the pin is held along it; `LockAspect` alone sizes both axes by one factor, the side or corner the box was pulled from staying where
/// the box asked it to be; both size locks, or either with `LockAspect`, refuse a size that differs, in words. → the shape, by its name, when a lock changed the size from the one
/// asked for (for the answer's words), else `None`.
pub(crate) fn resize_shape(
    doc: &mut Document,
    page: u32,
    id: u32,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<Option<super::protect::Passed>, Problem> {
    let before = doc.clone();
    let Resized { at, group, old_size, kept, held, size: (width, height) } =
        resize_cells_with(doc, page, id, Rect { x, y, width, height }, Asker::Person)?;
    // A group is one shape: its members follow its frame, by the formulas that tie them to it and, where they hold numbers, by the stretch of the frame. A size the shape keeps
    // is not stretched.
    let mut member_lines: Vec<u32> = Vec::new();
    if group {
        let mut left = super::scale::MAX_SCALED_MEMBERS;
        let new_size = (if kept.0 { old_size.0 } else { width }, if kept.1 { old_size.1 } else { height });
        super::scale::scale_members_of(doc, &at, old_size, new_size, &mut left, &mut member_lines)?;
    }
    settle(doc, &before, page, &[id], &member_lines)?;
    Ok(held.map(|locks| super::protect::Passed { id, name: super::protect::name_of(doc, &at, id), why: super::protect::Why::Own(locks.named()) }))
}

/// The writes of [`resize_shape`] and no recalculation after them: the cells of the frame (`Width`, `Height` and the pin, which is placed with the local pin the new size gives), for a caller that sizes many shapes and settles once (a fit of containers, `draw/container/fit.rs`).
pub(super) fn resize_cells(doc: &mut Document, page: u32, id: u32, x: f64, y: f64, width: f64, height: f64) -> Result<Resized, Problem> {
    resize_cells_with(doc, page, id, Rect { x, y, width, height }, Asker::Layout)
}

/// [`resize_cells`], and with `Asker::Person` the size locks of a person's resize ([`resize_shape`]); a layout's resize (a container's fit, a list, a swimlane) reads a lock only for a size that is a formula, as before.
fn resize_cells_with(doc: &mut Document, page: u32, id: u32, Rect { x, y, width, height }: Rect, asker: Asker) -> Result<Resized, Problem> {
    let (x, y, width, height) = (checked("x", x)?, checked("y", y)?, checked("width", width)?, checked("height", height)?);
    if width <= 0.0 || height <= 0.0 {
        return Err(Problem::bad("`width` and `height` must be more than 0"));
    }
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let (group, old_size, mut kept);
    let mut held = None;
    let (mut width, mut height) = (width, height);
    let ((x, y), pose) = {
        let reader = Reader::new(doc);
        if reader.is_one_d(&sheet) {
            return Err(Problem::failed("a connector is resized by moving its ends"));
        }
        if reader.groups_turn(&at) {
            return Err(Problem::failed("a member of a turned or flipped group cannot be resized yet"));
        }
        group = doc.shape(&at).is_some_and(|s| !s.children.is_empty());
        old_size = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
        kept = kept_sizes(&reader, &sheet);
        let corner = reader.point_from_page(&at, (x, y));
        let pose = reader.pose(&sheet);
        let mut corner = corner;
        if matches!(asker, Asker::Person) {
            let locks = super::protect::SizeLocks::of(&reader, &sheet);
            if locks.any() {
                match locks.size(old_size, (Some(width), Some(height))) {
                    super::protect::Sizes::Refused => {
                        return Err(super::protect::size_refusal(&super::protect::name_of(doc, &at, id), locks));
                    }
                    super::protect::Sizes::Kept => return Err(super::protect::kept_refusal(doc, &at, id, locks)),
                    super::protect::Sizes::To { width: w, height: h, held: changed } => {
                        if changed {
                            held = Some(locks);
                        }
                        kept = (kept.0 || locks.width, kept.1 || locks.height);
                        if locks.aspect && !(locks.width || locks.height) {
                            let loc = (reader.number(&sheet, "LocPinX"), reader.number(&sheet, "LocPinY"));
                            corner = proportional_corner(&pose, loc, old_size, corner, (width, height), (w, h));
                        }
                        (width, height) = (w, h);
                    }
                }
            }
        }
        (corner, pose)
    };
    // A group's members follow its size: one on a locked layer is not resized through it.
    if group {
        super::layers::refuse_locked_member(doc, page, &[id], "resized")?;
    }
    if !kept.0 {
        write_length(doc, &sheet, "Width", width)?;
    }
    if !kept.1 {
        write_length(doc, &sheet, "Height", height)?;
    }
    // The local pin for the new size, worked out on its own: the pin is placed with it, and the page is recalculated once.
    let loc_x = evaluate_number(doc, &sheet, "LocPinX").unwrap_or_else(|| Reader::new(doc).number(&sheet, "LocPinX"));
    let loc_y = evaluate_number(doc, &sheet, "LocPinY").unwrap_or_else(|| Reader::new(doc).number(&sheet, "LocPinY"));
    // The pin is the local pin carried from the corner by the turn and the flips (nothing for a shape that has neither).
    let (to_pin_x, to_pin_y) = pose.up_vector((loc_x, loc_y));
    let pin = (x + to_pin_x, y + to_pin_y);
    let (pin_x, pin_y) = if kept.0 || kept.1 { held_pin(&pose, pin, kept) } else { pin };
    write_length(doc, &sheet, "PinX", checked("x", pin_x)?)?;
    write_length(doc, &sheet, "PinY", checked("y", pin_y)?)?;
    Ok(Resized { at, group, old_size, kept, held, size: (width, height) })
}

/// Where the corner at (0, 0) of a shape's own frame goes when `LockAspect` makes the box `asked` (width, height, its corner at `corner` in the parent's frame) the box `sized`
/// Along each of the shape's own axes, an edge of the old box the asked box keeps stays, so the side or the corner pulled is the one that moves;
/// an axis the asked box does not change grows about its middle; and one whose two edges both move grows about the middle asked for. `pose` and `loc` (the local pin) are the
/// shape's before the resize, `old` its size.
fn proportional_corner(pose: &Pose, loc: P, old: (f64, f64), corner: P, asked: (f64, f64), sized: (f64, f64)) -> P {
    // The corner asked for, in the shape's own frame as it is now (its box from (0, 0) to its size).
    let (lx, ly) = {
        let (dx, dy) = pose.down_vector((corner.0 - pose.pin.0, corner.1 - pose.pin.1));
        (dx + loc.0, dy + loc.1)
    };
    let own = (super::protect::proportional_low(lx, asked.0, old.0, sized.0), super::protect::proportional_low(ly, asked.1, old.1, sized.1));
    let (ux, uy) = pose.up_vector((own.0 - loc.0, own.1 - loc.1));
    (pose.pin.0 + ux, pose.pin.1 + uy)
}

/// Which sizes of a shape a resize of it leaves alone: `(width, height)`, each by [`keeps`].
pub(super) fn kept_sizes(reader: &Reader<'_>, sheet: &SheetRef) -> (bool, bool) {
    (keeps(reader, sheet, "LockWidth", "Width"), keeps(reader, sheet, "LockHeight", "Height"))
}

/// Whether a resize of one shape leaves its `name` size cell (`Width` or `Height`) alone: its lock (`LockWidth`, `LockHeight`) is set **and the cell holds a
/// formula**, which is what a group made of compartments has for its height (the sum of theirs), and which a write would replace or a `GUARD` would refuse. A locked size that is a number is
/// written: `shape.resize` with one `id` and the window's handles do not read the locks otherwise (those with `ids` do, `draw/place/scale.rs`).
fn keeps(reader: &Reader<'_>, sheet: &SheetRef, lock: &str, name: &str) -> bool {
    reader.number(sheet, lock) != 0.0
        && reader
            .resolver()
            .resolve(sheet, &CellAddr::direct(name))
            .is_some_and(|found| found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit)))
}

/// The pin a resize puts a shape at when it keeps a size: the pin the box asks for, held where it is along each axis of the shape's own frame that is kept. A shape whose height is its text's keeps
/// the pin it has on that axis (its top edge if the pin is there, its middle if it is in the middle), and the text that wraps differently in a new width moves nothing of it.
fn held_pin(pose: &Pose, want: P, (width, height): (bool, bool)) -> P {
    let (dx, dy) = pose.down_vector((want.0 - pose.pin.0, want.1 - pose.pin.1));
    let (dx, dy) = (if width { 0.0 } else { dx }, if height { 0.0 } else { dy });
    let (ux, uy) = pose.up_vector((dx, dy));
    (pose.pin.0 + ux, pose.pin.1 + uy)
}

/// What a cell directly under `sheet` works out to now, if it is a number.
pub(super) fn evaluate_number(doc: &Document, sheet: &SheetRef, name: &str) -> Option<f64> {
    let mut ctx = EvalCtx::new(crate::measure::eval_options(), Budget::default());
    match diacraft_calc::evaluate(doc, &CellAddress::new(sheet.clone(), CellAddr::direct(name)), &mut ctx) {
        Calc::Number(q) if q.stored.is_finite() => Some(q.stored),
        _ => None,
    }
}

/// Deletes shapes and everything inside them. A connector glued to a deleted shape stays, and the end that was glued becomes a plain
/// point where it was (ours); its `Connect` row goes. The `Connect` rows of a deleted connector go too. Masters stay in the
/// document whether or not an instance is left. → how many shapes were named, an `ID` named twice counted
/// once.
pub fn delete_shapes(doc: &mut Document, page: u32, ids: &[u32]) -> Result<usize, Problem> {
    let ids: BTreeSet<u32> = ids.iter().copied().collect();
    let mut paths: Vec<Vec<u32>> = Vec::with_capacity(ids.len());
    let mut gone: BTreeSet<u32> = BTreeSet::new();
    // Found in one walk of the page, where a search for each walks the page from its top for each; the lowest `ID` missing is refused.
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    for id in &ids {
        let at = named.require(*id)?;
        if let Some(shape) = doc.shape(&at) {
            gone.extend(subtree_ids(shape));
        }
        paths.push(at.path);
    }
    delete_paths_with_callouts(doc, page, paths, &gone)?;
    Ok(ids.len())
}

/// The connectors a delete of the shapes `ids` takes along: every shape outside `ids` (and outside what `ids` hold) that a `Connect` row glues, by its begin or its end, to
/// one of the shapes `ids` or to a shape inside one, in ascending `ID` order, **but not one that the pointer cannot pick** (on a locked layer, or on hidden ones only: the window leaves
/// such a connector with a free end, and so does a delete). A row names a shape by its `ID` and finds the first shape of that `ID` in document order, so a row that names
/// an `ID` which a shape that stays has first is no row of a shape that goes (as `delete_shapes` reads it). A row that names a connector the page does not hold is passed over, and a
/// connector named twice is one. At most [`MAX_CONNECTORS_ALONG`]; more is refused in words, with nothing changed.
///
/// **What it costs.** A page with no `Connect` row, or none that glues a shape that stays, costs one pass over its rows and no walk of the page; else a few walks of it, however many shapes and
/// connectors there are: one finds the shapes `ids` name, one what is inside them, one the connectors, and the layers of the page, when it has any that is not plain, one more.
pub(crate) fn glued_connectors(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let Some(rows) = doc.page(page).map(|p| &p.connects) else { return Ok(Vec::new()) };
    let named: HashSet<u32> = ids.iter().copied().collect();
    let is_end = |c: &diacraft_doc::Connect| end_cells(c.from_cell.as_deref()).is_some();
    if !rows.iter().any(|c| !named.contains(&c.from_sheet) && is_end(c)) {
        return Ok(Vec::new());
    }
    // What goes: the shapes named and everything inside them, by the `ID`s that a `Connect` row finds in them.
    let found = scan::Named::of(doc, page, named.iter().copied())?;
    let (mut paths, mut inside): (Vec<Vec<u32>>, BTreeSet<u32>) = (Vec::new(), BTreeSet::new());
    for id in &named {
        if let Some((at, shape)) = found.get(*id).and_then(|at| doc.shape(at).map(|shape| (at, shape))) {
            inside.extend(subtree_ids(shape));
            paths.push(at.path.clone());
        }
    }
    let gone = named_by(doc, page, &paths, &inside)?;
    let wanted: BTreeSet<u32> =
        rows.iter().filter(|c| is_end(c) && gone.contains(&c.to_sheet) && !gone.contains(&c.from_sheet)).map(|c| c.from_sheet).collect();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let there = scan::find_named(doc, page, &wanted.iter().copied().collect())?;
    let standing = super::layers::page_standing(doc, page)?;
    let along: Vec<u32> =
        wanted.into_iter().filter(|id| there.contains_key(id) && !standing.get(id).is_some_and(|st| st.locked || st.hidden)).collect();
    if along.len() > MAX_CONNECTORS_ALONG {
        return Err(Problem::bad(format!(
            "{} connectors are glued to the shapes, and a delete takes at most {MAX_CONNECTORS_ALONG} along: delete some of them first, or give connectors: false to leave them with a free end",
            along.len()
        )));
    }
    Ok(along)
}

/// Takes out the shapes at `paths` (their members go with them), whose `ID`s and those of everything inside them are `gone`: the rest of
/// [`delete_shapes`], for a caller that has found the shapes already (`edit.cut`, which found them in one walk of the page).
pub(crate) fn delete_paths(doc: &mut Document, page: u32, paths: Vec<Vec<u32>>, gone: &BTreeSet<u32>) -> Result<(), Problem> {
    delete_inner(doc, page, paths, gone, false)
}

/// [`delete_paths`] for a delete the person asks for (`shape.delete`, a cut, the shapes of a layer): **the callouts tied to the shapes that go go with them**, and a callout that goes is taken out of the
/// `Relationships` of the shape it points at, which stays (`callouts.rs`). A shape operation deletes its originals with [`delete_paths`]: their callouts are left, tied to nothing, as
/// `shape-operations.md` R14 says.
pub(super) fn delete_paths_with_callouts(doc: &mut Document, page: u32, paths: Vec<Vec<u32>>, gone: &BTreeSet<u32>) -> Result<(), Problem> {
    delete_inner(doc, page, paths, gone, true)
}

fn delete_inner(doc: &mut Document, page: u32, mut paths: Vec<Vec<u32>>, gone: &BTreeSet<u32>, callouts: bool) -> Result<(), Problem> {
    let before = doc.clone();
    let forgotten = super::forget::forget(doc, page, &mut paths, gone, callouts)?;
    // Later siblings and deeper shapes first, so that a removal does not move one still to be removed.
    paths.shared_sort_by(|a, b| b.cmp(a));
    paths.dedup();
    for path in paths {
        remove_at(doc, page, &path);
    }
    settle(doc, &before, page, &[], &forgotten.unglued)?;
    // A connector that went takes its jumps with it: the connectors it crossed are plain where it was.
    let removed: Vec<u32> = forgotten.gone.iter().copied().collect();
    jumps::refresh(doc, &before, page, &removed, false)
}

/// The `ID`s of `gone` (those of the shapes at `paths` and of everything inside them) whose first shape on the page, in document order, is one of them: what
/// a `Connect` row or a reference that names the `ID` finds. On a page whose `ID`s are all different that is every one of `gone`.
pub(super) fn named_by(doc: &Document, page: u32, paths: &[Vec<u32>], gone: &BTreeSet<u32>) -> Result<BTreeSet<u32>, Problem> {
    let wanted: HashSet<u32> = gone.iter().copied().collect();
    let found = scan::scan(doc, page, &wanted)?;
    // A shape is one of those taken out when a path of theirs is the start of its own: its depth's worth of lookups, whatever the number of paths.
    let taken: HashSet<&[u32]> = paths.iter().map(Vec::as_slice).collect();
    let inside = |at: &ShapeRef| (1..=at.path.len()).any(|k| at.path.get(..k).is_some_and(|start| taken.contains(start)));
    Ok(gone.iter().copied().filter(|id| found.found.get(id).is_some_and(inside)).collect())
}

/// The connectors outside `gone` glued to a shape inside it, each end made a plain point where it is. → their `ID`s.
///
/// The connectors are found in **one walk of the page** (`scan::scan`), not by a search from the top of the page for each `Connect` row, which was
/// the product of the rows and the shapes (500,000 connectors glued to one group is about 1e11 visits).
pub(super) fn unglue_connectors(doc: &mut Document, page: u32, gone: &BTreeSet<u32>) -> Result<Vec<u32>, Problem> {
    let Some(p) = doc.page(page) else { return Ok(Vec::new()) };
    let rows: Vec<(&diacraft_doc::Connect, (&'static str, &'static str))> = p
        .connects
        .iter()
        .filter(|c| gone.contains(&c.to_sheet) && !gone.contains(&c.from_sheet))
        .filter_map(|c| Some((c, end_cells(c.from_cell.as_deref())?)))
        .collect();
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let wanted: HashSet<u32> = rows.iter().map(|(c, _)| c.from_sheet).collect();
    let found = scan::scan(doc, page, &wanted)?;
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::with_capacity(rows.len() * 2);
    let mut ids: BTreeSet<u32> = BTreeSet::new();
    {
        let reader = Reader::new(doc);
        for (c, (x_cell, y_cell)) in rows {
            let Some(at) = found.found.get(&c.from_sheet) else { continue };
            let sheet = SheetRef::Shape(at.clone());
            for name in [x_cell, y_cell] {
                let value = reader.number(&sheet, name);
                writes.push((
                    sheet.clone(),
                    CellAddr::direct(name),
                    CellEdit::Cell(Cell::constant(Value::from_text(&stencil::number_text(value))).with_unit("IN")),
                ));
            }
            // The trigger of an end glued to the whole of the shape that goes names it: the application writes `_XFTRIGGER(REF())` for a shape that is gone.
            let which = if x_cell == "BeginX" { Which::Begin } else { Which::End };
            let trigger = walkglue::trigger_name(which);
            if let Some(cell) =
                doc.shape(at).and_then(|shape| shape.sheet.cell(trigger)).and_then(|cell| walkglue::trigger_after_delete(cell, c.to_sheet))
            {
                writes.push((sheet.clone(), CellAddr::direct(trigger), CellEdit::Cell(cell)));
            }
            ids.insert(c.from_sheet);
        }
    }
    write_cells(doc, writes)?;
    Ok(ids.into_iter().collect())
}

/// The two cells of the end a `Connect` row's `FromCell` names.
pub(super) fn end_cells(from_cell: Option<&str>) -> Option<(&'static str, &'static str)> {
    match from_cell {
        Some("BeginX") | Some("BeginY") => Some(("BeginX", "BeginY")),
        Some("EndX") | Some("EndY") => Some(("EndX", "EndY")),
        _ => None,
    }
}

/// Takes the shape at `path` out of its parent.
pub(super) fn remove_at(doc: &mut Document, page: u32, path: &[u32]) {
    let Some((last, parent)) = path.split_last() else { return };
    let Ok(last) = usize::try_from(*last) else { return };
    if parent.is_empty() {
        if let Some(p) = page_mut(doc, page) {
            p.remove_shape(last);
        }
    } else if let Some(shape) = shape_mut(doc, page, parent) {
        shape.remove_member(last);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/shapes/left_words_tests.rs"]
mod left_words_tests;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/shapes/tests.rs"]
mod tests;
