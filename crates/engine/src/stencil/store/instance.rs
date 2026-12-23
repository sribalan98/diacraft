//! Dropping a master of an opened stencil on a page: the master is brought into the document (`bring.rs`) and an instance of it put where the person
//! points. A built-in group master is dropped by the same code ([`drop_group_master`]), once `ensure_master_in` has copied it in.
//!
//! The rules are `docs/commands/stencils.md`, with "Dropping a master on a page of another
//! drawing scale". Everything is read from the drawing's master the instance names, which may find to differ from the stencil's, so that the
//! instance and its master agree. The instance holds what differs and the master shape's `Type`; a grouped master's
//! instance lists every descendant by `MasterShape`, unless they are more than [`MAX_LISTED_MEMBERS`]; a master of several top-level shapes
//! drops as a group framed by the members' joint box on the master's page; and beyond the range of eight of
//! the page's drawing scale (`draw/page/drop_scale.rs`) the instance keeps the master's size on paper.

mod alike;
mod placement;
mod scaled;

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Resolver, Shape, ShapeList, ShapeRef, ShapeType, SheetRef,
    TextPart, Value,
};

use crate::draw::drop_scale::Scaling;
use crate::draw::worked::Worked;
use crate::draw::{DropInfo, Follow, Pose, Problem, below, charge_all, checked, localise_geometry, page_mut, page_stats, require_page, shape_mut};
use crate::stencil::bring::{Brought, bring_master};
use crate::stencil::opened::{MasterEntry, OpenedStencil};
use crate::stencil::{MasterSpec, Units, ensure_master_in, number_text};
use crate::text::shown;

pub(crate) use alike::share_with_the_last;
use placement::{instance_sheet, list_members, settle_instance};
use scaled::{layout_many, layout_one};

/// The most descendants of a group master's shape an instance lists as members.
pub(crate) const MAX_LISTED_MEMBERS: usize = 5_000;

/// What a drop of an opened stencil's master made.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct OpenedDrop {
    pub(crate) info: DropInfo,
    pub(crate) brought: Brought,
    /// The highest `ID` the drop gave on the page: the instance's, or its last member's. The session's mark ([`crate::Session::note_id`]).
    pub(crate) highest_id: u32,
}

/// A shape's pose and size as its master holds them.
struct Geometry {
    width: f64,
    height: f64,
    pose: Pose,
}

/// The cells an instance holds, and what it is made of, worked out from the drawing's master and nothing else.
struct Layout {
    kind: ShapeType,
    /// The cells the instance holds.
    cells: Vec<(&'static str, f64)>,
    /// The cells a drop beyond the range of eight scaled, written with all their digits (the size of the shape, or the frame of a group).
    exact: Vec<(&'static str, f64)>,
    /// The ratio written as `DropOnPageScale` on the instance: a drop beyond the range of eight.
    factor: Option<f64>,
    /// Words for a ratio of scales that was left unused (the master is dropped as within the range).
    note: Option<String>,
    /// The ends of the instance when it is a line (`BeginX`, `BeginY`, `EndX`, `EndY`), so that its pin can be checked against them once what reads
    /// them is worked out ([`fix_pins`]).
    ends: Option<[f64; 4]>,
    /// The members of a group made of several top-level shapes, each with the cells it holds; empty for a master of one shape.
    members: Vec<Member>,
    /// How many shapes the instance and everything it lists are, for the page's cap.
    shapes: usize,
}

/// A member of the instance of a master of several shapes, and the cells it holds. `below` says whether the master shape's own descendants are
/// listed under it.
struct Member {
    /// The position of the master shape it stands for, among the master's top-level shapes.
    of: usize,
    cells: Vec<(&'static str, f64)>,
    /// What a drop beyond the range of eight scaled: the pin or the ends in the group's frame, and the size, written with all their digits.
    exact: Vec<(&'static str, f64)>,
    /// The ratio the member that stands for a top-level shape holds as its own `DropOnPageScale`.
    factor: Option<f64>,
    /// The ends of the member in the group's frame, for a member that is a line, checked as the instance's are.
    ends: Option<[f64; 4]>,
    below: bool,
}

/// Where and how an instance of a master the document holds is put on a page.
struct Placement<'a> {
    page: u32,
    /// The `ID` of the master in the document.
    master: u32,
    /// The instance's `ID`, which every one it lists is above.
    id: u32,
    /// How many shapes the page holds before the drop.
    count: usize,
    /// Where the middle goes.
    at: (f64, f64),
    /// The master's name for a refusal's words.
    named: &'a str,
    /// Whether a member whose master shape's text holds fields keeps that text ([`members`]).
    fields: bool,
    /// Whether the drop follows the page's drawing scale (`draw/page/drop_scale.rs`).
    follow: Follow,
}

/// How many shapes are below `shape`, counted no further than `cap + 1`: iterative, and no deeper than the model allows.
fn descendants(shape: &Shape, cap: usize) -> usize {
    let mut count = 0_usize;
    let mut work: Vec<(&ShapeList, usize)> = vec![(&shape.children, 1)];
    while let Some((list, depth)) = work.pop() {
        count = count.saturating_add(list.iter().filter(|c| !c.del).count());
        if count > cap {
            return count;
        }
        if depth < MAX_SHAPE_DEPTH {
            work.extend(list.iter().filter(|c| !c.del && !c.children.is_empty()).map(|c| (&c.children, depth + 1)));
        }
    }
    count
}

/// The text that the shape of an instance standing for `of`, a master's shape, holds of its own: `of`'s, where `fields` says so (**a built-in group master's**) and that text holds a
/// field. The shown form of a field lives in the text that holds it, as a dropped shape's does, so the shape must hold the text for the field to be refreshed when the group's Shape Data
/// changes. `None` for any other text, which the instance shows from its master.
fn own_text(of: &Shape, fields: bool) -> Option<Arc<diacraft_doc::Text>> {
    of.text.clone().filter(|text| fields && text.parts.iter().any(|p| matches!(p, TextPart::Fld { .. })))
}

/// The members of an instance of the group `list` belongs to: a shape for each of `list` that is not deleted, standing for it, and its own members,
/// with `ID`s taken from `next` on. Depth-first in the master's order. Recursion is as deep as the model allows and no
/// deeper. `fields` says whether a member keeps a text of its own ([`own_text`]).
fn members(list: &ShapeList, next: &mut u32, depth: usize, fields: bool) -> Result<ShapeList, Problem> {
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
    for child in list.iter().filter(|c| !c.del) {
        let id = *next;
        *next = next.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        let mut member = Shape::new(id);
        member.kind = child.kind.clone();
        member.master_shape = Some(child.id);
        member.text = own_text(child, fields);
        if depth < MAX_SHAPE_DEPTH && !child.children.is_empty() {
            member.children = members(&child.children, next, depth + 1, fields)?;
        }
        out.push(Arc::new(member));
    }
    Ok(ShapeList::from_vec(out))
}

/// The number a cell of a master's shape holds, found by inheritance.
///
/// A cell that holds a formula and no saved value is what the formula works out to, as the picture reads it: a master sized by `=1+1` is two inches wide.
fn number(worked: &Worked<'_>, sheet: &SheetRef, name: &str) -> Option<f64> {
    worked.number_named(sheet, name).filter(|n| n.is_finite())
}

/// Whether the shape is one-dimensional: all four end cells are there after inheritance.
fn is_one_d(res: &Resolver<'_>, sheet: &SheetRef) -> bool {
    ["BeginX", "BeginY", "EndX", "EndY"]
        .iter()
        .all(|name| res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|f| f.formula.cell.is_some() || f.value.cell.is_some()))
}

fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

fn geometry(worked: &Worked<'_>, sheet: &SheetRef) -> Geometry {
    let n = |name: &str| number(worked, sheet, name);
    let (width, height) = (n("Width").unwrap_or(0.0), n("Height").unwrap_or(0.0));
    Geometry {
        width,
        height,
        pose: Pose {
            pin: (n("PinX").unwrap_or(0.0), n("PinY").unwrap_or(0.0)),
            loc: (n("LocPinX").unwrap_or(0.0), n("LocPinY").unwrap_or(0.0)),
            angle: n("Angle").unwrap_or(0.0),
            flip_x: n("FlipX").unwrap_or(0.0) != 0.0,
            flip_y: n("FlipY").unwrap_or(0.0) != 0.0,
        },
    }
}

/// `PinX` and `PinY` that put the centre of the box at (`x`, `y`): the centre carried through the shape's turn and flips about its pin says where
/// the pin lands relative to it.
fn centre_cells(g: &Geometry, x: f64, y: f64) -> Vec<(&'static str, f64)> {
    let at_origin = Pose { pin: (0.0, 0.0), ..g.pose };
    let offset = at_origin.up((g.width / 2.0, g.height / 2.0));
    vec![("PinX", x - offset.0), ("PinY", y - offset.1)]
}

/// The corners of a shape's box on the master's page: its own box carried through its pose.
fn page_box(g: &Geometry) -> [(f64, f64); 4] {
    [(0.0, 0.0), (g.width, 0.0), (g.width, g.height), (0.0, g.height)].map(|p| g.pose.up(p))
}

fn top_sheet(mid: u32, at: usize) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Master(mid), u32::try_from(at).unwrap_or(u32::MAX)))
}

/// What an instance of master `mid` of `doc` is, where (`x`, `y`) is the centre, or why there can be none. `scaling` is what the page's drawing scale makes of the drop
/// (`draw/page/drop_scale.rs`): beyond the range of eight the sizes, the ends and the offsets of a group's members are the master's times the ratio. A size, end or offset that would
/// not be a usable number makes it a drop within the range, with words.
fn layout(doc: &Document, mid: u32, x: f64, y: f64, named: &str, scaling: &Scaling) -> Result<Layout, Problem> {
    if let Some(plan) = layout_scaled(doc, mid, x, y, named, scaling)? {
        return Ok(plan);
    }
    let down = scaling.too_big();
    let mut plan = layout_scaled(doc, mid, x, y, named, &down)?.ok_or_else(|| Problem::failed("the master went away"))?;
    plan.note = down.note().map(str::to_owned);
    Ok(plan)
}

/// [`layout`] for one `scaling`: `None` when a scaled value would not be a finite number within [`crate::draw::MAX_COORD`].
fn layout_scaled(doc: &Document, mid: u32, x: f64, y: f64, named: &str, scaling: &Scaling) -> Result<Option<Layout>, Problem> {
    let master = doc.master(mid).ok_or_else(|| Problem::failed("the master went away"))?;
    let live: Vec<usize> = master.shapes.iter().enumerate().filter(|(_, s)| !s.del).map(|(at, _)| at).collect();
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let note = scaling.note().map(str::to_owned);
    match live.as_slice() {
        [] => Err(Problem::failed(format!("master `{named}` holds no shapes, so there is nothing to drop"))),
        [only] => layout_one(master, *only, (x, y), scaling, &res, &worked, note),
        many => {
            if many.len() > MAX_LISTED_MEMBERS {
                return Err(Problem::failed(format!(
                    "master `{named}` holds {} shapes at its top level, more than the {MAX_LISTED_MEMBERS} a drop lists as the members of its group",
                    many.len()
                )));
            }
            layout_many(master, many, (x, y), scaling, &res, &worked, note)
        }
    }
}

/// How far along a line, from its begin to its end, its pin is: `LocPinX` of its `Width` (the pin is midway only
/// when `LocPinX` is half the width). A line whose `Width` or `LocPinX` cannot be read, or whose width is nothing, has its pin midway.
fn along(worked: &Worked<'_>, sheet: &SheetRef) -> f64 {
    match (number(worked, sheet, "LocPinX"), number(worked, sheet, "Width")) {
        (Some(loc), Some(width)) if width > 1e-9 => loc / width,
        _ => 0.5,
    }
}

/// A line's pin, set where its ends and its `LocPinX` put it, when it is a number and not where they put it: the cells set, with the path below the
/// instance of the shape each is on, for what reads them to be worked out again.
///
/// A master holds the pin of a line as numbers (a file may, and a pin a formula of the ends is worked out already by the instance's ends). The
/// number is a place on the master's page, which a drop has moved the ends away from, so the instance gets a pin of its own: `begin + (LocPinX /
/// Width) * (end - begin)`, the point of the line `LocPinX` names, which is the middle only when `LocPinX` is half the width. **A
/// pin that has a formula is left as it is**: the recalculation that follows the ends has worked it out, and it is the master's statement of where
/// the pin is. A member's pin is in its group's frame, and the master's number is in the master's page.
fn fix_pins(doc: &mut Document, page: u32, at: &ShapeRef, lines: &[(Vec<u32>, [f64; 4])]) -> Result<Vec<(Vec<u32>, &'static str)>, Problem> {
    let now = Resolver::new(doc);
    let worked = Worked::new(doc);
    let mut fixes: Vec<(Vec<u32>, &'static str, f64)> = Vec::new();
    for (below, ends) in lines {
        let mut path = at.clone();
        path.path.extend(below.iter().copied());
        let sheet = SheetRef::Shape(path);
        let t = along(&worked, &sheet);
        for (name, want) in [("PinX", ends[0] + t * (ends[2] - ends[0])), ("PinY", ends[1] + t * (ends[3] - ends[1]))] {
            let Some(found) = now.resolve(&sheet, &CellAddr::direct(name)) else { continue };
            let formula = found.formula.cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)));
            let off = number(&worked, &sheet, name).is_some_and(|got| (got - want).abs() > 1e-9);
            if off && !formula {
                fixes.push((below.clone(), name, want));
            }
        }
    }
    drop(now);
    drop(worked);
    let mut set = Vec::with_capacity(fixes.len());
    for (below, name, want) in fixes {
        let mut path = at.path.clone();
        path.extend(below.iter().copied());
        if let Some(shape) = shape_mut(doc, page, &path) {
            shape.counted_sheet().set_cell(&CellAddr::direct(name), length(checked(name, want)?)).map_err(|e| Problem::failed(e.to_string()))?;
            set.push((below, name));
        }
    }
    Ok(set)
}

/// Drops master `entry` of `stencil` centred at (`x`, `y`) on `page`, in the page's drawing units, with an `ID` above `above` and above every
/// `ID` on the page ([`crate::draw::drop_shape_above`] says why). The document is as it was when this fails.
pub(crate) fn drop_opened(
    doc: &mut Document,
    page: u32,
    stencil: &OpenedStencil,
    entry: &MasterEntry,
    x: f64,
    y: f64,
    above: u32,
) -> Result<OpenedDrop, Problem> {
    drop_opened_following(doc, page, stencil, entry, (x, y), above, Follow::Page)
}

/// [`drop_opened`] that says whether the drop follows the page's drawing scale ([`Follow::Page`]: every drop; [`Follow::Never`]: Change Shape's trial instance, which is not a drop on a page).
pub(crate) fn drop_opened_following(
    doc: &mut Document,
    page: u32,
    stencil: &OpenedStencil,
    entry: &MasterEntry,
    (x, y): (f64, f64),
    above: u32,
    follow: Follow,
) -> Result<OpenedDrop, Problem> {
    // The master is brought in before the instance is made from it, and a refusal after that must not leave it there.
    finishing(doc, page, follow, |doc| drop_into(doc, page, stencil, entry, (x, y), above, follow))
}

/// Drops the instance of master `master`, which the drawing holds already, centred at (`x`, `y`) on `page`, as [`drop_opened`] drops a stencil's: no master is brought in or matched,
/// the drawing's own is the one the instance names (the Document Stencil). The document is as it was when this fails.
pub(crate) fn drop_own(doc: &mut Document, page: u32, master: u32, (x, y): (f64, f64), above: u32, follow: Follow) -> Result<OpenedDrop, Problem> {
    finishing(doc, page, follow, |doc| drop_held(doc, page, master, (x, y), above, follow))
}

/// Runs a drop, `make`, and what follows a drop on a page; the document is put back when either fails.
fn finishing(
    doc: &mut Document,
    page: u32,
    follow: Follow,
    make: impl FnOnce(&mut Document) -> Result<OpenedDrop, Problem>,
) -> Result<OpenedDrop, Problem> {
    let saved = doc.clone();
    let mut done = make(doc);
    // A page-sized master of a file stands as a built-in one does. Change Shape's trial is no drop on a page.
    if follow != Follow::Never {
        done = done.and_then(|mut made| {
            crate::draw::page_sized::stand(doc, page, &mut made.info)?;
            // A plant of a crop stencil shows its spacing in the units of the page.
            crate::draw::garden::spacing_in_page_units(doc, page, made.info.id)?;
            // A component of a process diagram takes its tag's number.
            crate::draw::component_tags::arrive(doc, page, &[made.info.id])?;
            // The shape and its members join the layers their master shapes list; one passed over is said in the answer's note.
            let passed = crate::draw::layers::join_master_layers(doc, page, made.info.id)?;
            made.info.note = made.info.note.take().into_iter().chain(passed).reduce(|all, one| format!("{all}; {one}"));
            Ok(made)
        });
    }
    if done.is_err() {
        *doc = saved;
    }
    done
}

/// Where a drop goes and what it is given: the place checked, the `ID` of the new shape (above `above` and every `ID` on the page) and how many shapes the page holds.
fn drop_ready(doc: &Document, page: u32, (x, y): (f64, f64), above: u32) -> Result<((f64, f64), u32, usize), Problem> {
    let (x, y) = (checked("x", x)?, checked("y", y)?);
    require_page(doc, page)?;
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count >= MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let id = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    Ok(((x, y), id, count))
}

fn drop_held(doc: &mut Document, page: u32, master: u32, at: (f64, f64), above: u32, follow: Follow) -> Result<OpenedDrop, Problem> {
    let (at, id, count) = drop_ready(doc, page, at, above)?;
    let held = doc.master(master).ok_or_else(|| Problem::failed("the master is not in the drawing"))?;
    let name = [held.name.as_deref(), held.name_u.as_deref()].into_iter().flatten().map(str::trim).find(|n| !n.is_empty());
    let named = name.map_or_else(|| format!("Master {master}"), |n| shown(n, 64));
    if held.shapes.iter().all(|s| s.del) {
        return Err(Problem::failed(format!("master `{named}` holds no shapes, so there is nothing to drop")));
    }
    let placed = Placement { page, master, id, count, at, named: &named, fields: false, follow };
    let (info, highest_id) = place(doc, &placed)?;
    Ok(OpenedDrop { info, brought: Brought { id: master, ..Brought::default() }, highest_id })
}

fn drop_into(
    doc: &mut Document,
    page: u32,
    stencil: &OpenedStencil,
    entry: &MasterEntry,
    at: (f64, f64),
    above: u32,
    follow: Follow,
) -> Result<OpenedDrop, Problem> {
    let ((x, y), id, count) = drop_ready(doc, page, at, above)?;
    let named = shown(&entry.name, 64);
    if entry.top_shapes == 0 {
        return Err(Problem::failed(format!("master `{named}` holds no shapes, so there is nothing to drop")));
    }
    let refused = |why: String| Problem::failed(format!("master `{named}` cannot be dropped: {why}"));
    let (from, position) = stencil.source(entry).map_err(refused)?;
    let brought = bring_master(doc, &from, position, stencil.identity(entry)).map_err(|r| refused(r.to_string()))?;
    let placed = Placement { page, master: brought.id, id, count, at: (x, y), named: &named, fields: false, follow };
    let (info, highest_id) = place(doc, &placed)?;
    Ok(OpenedDrop { info, brought, highest_id })
}

/// Drops the built-in group master `spec` centred at (`x`, `y`) on `page`, in the page's drawing units, with an `ID` above `above` and above every `ID` on the page
/// ([`crate::draw::drop_shape_above`] says why): the same drop as a stencil file's master of a group (are one code), **the
/// instance holds only its pin and lists a member for each member of the master**, each with a local copy of its master shape's geometry, and the text of a member whose master shape's text holds
/// fields. The document is as it was when this fails.
pub(crate) fn drop_group_master(
    doc: &mut Document,
    page: u32,
    spec: &MasterSpec,
    (x, y): (f64, f64),
    above: u32,
    follow: Follow,
) -> Result<DropInfo, Problem> {
    let saved = doc.clone();
    let done = drop_group_inner(doc, page, spec, (x, y), above, follow);
    if done.is_err() {
        *doc = saved;
    }
    done
}

fn drop_group_inner(doc: &mut Document, page: u32, spec: &MasterSpec, (x, y): (f64, f64), above: u32, follow: Follow) -> Result<DropInfo, Problem> {
    let (x, y) = (checked("x", x)?, checked("y", y)?);
    require_page(doc, page)?;
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count >= MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let id = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    // The master of the units of the page, as a plain shape's drop takes it.
    let master = ensure_master_in(doc, spec, Units::of_page(doc, page))?;
    let placed = Placement { page, master, id, count, at: (x, y), named: &shown(spec.name, 64), fields: true, follow };
    let info = place(doc, &placed).map(|(info, _)| info)?;
    // A position of the org chart families: the group's own text and marker, and each member's part (the position group contract).
    crate::stencil::orgchart::dress_drop(doc, page, info.id, spec)?;
    Ok(info)
}

/// Gives the instance `id` of `page`, an instance of the master `master` whose one shape is a group, the members that shape has, as the drop of a group master lists them: a shape for each
/// descendant, `master_shape` naming it, with `ID`s above `above` and every `ID` on the page, within the page's limit of shapes and the depth a shape may have, each member holding a copy of
/// its master shape's geometry. **GEN-1D-2**: a one-dimensional group master drops as the line the connector path makes, and this gives it its members. → the
/// highest `ID` on the page after. A master of no group gives `None` and changes nothing, and so does a refusal. The caller works the formulas out.
pub(crate) fn attach_members(doc: &mut Document, page: u32, id: u32, master: u32, above: u32) -> Result<Option<u32>, Problem> {
    let Some(of) = doc.master(master).and_then(|m| m.shapes.iter().find(|s| !s.del)).filter(|s| s.children.iter().any(|c| !c.del)) else {
        return Ok(None);
    };
    let list = of.children.clone();
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let more = descendants(of, MAX_SHAPES_PER_PAGE);
    if count.saturating_add(more) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let mut next = highest.max(above).max(id).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    let children = members(&list, &mut next, 1, true)?;
    let at = crate::draw::page_index::find_shape(doc, page, id).ok_or_else(|| Problem::failed("the new shape went away"))?;
    let saved = doc.clone();
    let Some(shape) = shape_mut(doc, page, &at.path) else { return Err(Problem::failed("the new shape went away")) };
    shape.kind = ShapeType::Group;
    shape.children = children;
    let listed = below(doc, &at);
    if charge_all(doc, &listed).is_ok()
        && let Err(refused) = localise_geometry(doc, page, &listed)
    {
        *doc = saved;
        return Err(refused);
    }
    Ok(Some(next.saturating_sub(1)))
}

/// Puts an instance of the master `placed.master`, which `doc` holds, on the page, and lists its members. → what the drop made, and the highest `ID` it gave.
fn place(doc: &mut Document, placed: &Placement<'_>) -> Result<(DropInfo, u32), Problem> {
    let Placement { page, master: master_id, id, count, at: (x, y), named, fields, follow } = *placed;
    // From here on everything is read from the drawing's master, the one the instance names.
    let master = Arc::clone(doc.master(master_id).ok_or_else(|| Problem::failed("the master went away"))?);
    let scaling = if follow == Follow::Never { Scaling::none() } else { Scaling::read(doc, page, master_id) };
    let plan = layout(doc, master_id, x, y, named, &scaling)?;
    if count.saturating_add(plan.shapes) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let name = crate::draw::names::instance_name(doc, page, master.name.as_deref().or(master.name_u.as_deref()).unwrap_or(""), id, None);
    let mut instance = Shape::new(id);
    crate::draw::names::set_name(&mut instance, Arc::clone(&name));
    instance.kind = plan.kind.clone();
    instance.master = Some(master_id);
    instance.sheet = Arc::new(instance_sheet(&plan)?);

    // The members, listed as a file lists them: a shape for each descendant, with an `ID` of its own on the page (and the cells that place a group's
    // members in the group's frame).
    let mut next = id.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    if plan.members.is_empty() {
        let live = master.shapes.iter().position(|s| !s.del);
        if let Some(shape) = live.and_then(|at| master.shapes.get(at))
            && plan.shapes > 1
        {
            // The group's own shape keeps a text on the same terms as a member of it (a UML Node's name ends in a field).
            instance.text = own_text(shape, fields);
        }
    }
    let (children, written, lines) = list_members(&master, &plan, &mut next, fields)?;
    instance.children = children;
    let highest_id = next.saturating_sub(1).max(id);
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(instance));
    let at = crate::draw::page_index::find_shape(doc, page, id).ok_or_else(|| Problem::failed("the new shape went away"))?;
    // A part of a chart or a timeline names the frame or the line dropped with it, not the shape of the page that has its master's number.
    crate::schedule::parts::tie_dropped(doc, page, &at, &master)?;
    settle_instance(doc, page, &at, &plan, &written, &lines, (x, y), follow)?;
    share_with_the_last(doc, page, &at);
    let worked = Worked::new(doc);
    let sheet = SheetRef::Shape(at);
    let (width, height) = (number(&worked, &sheet, "Width").unwrap_or(0.0), number(&worked, &sheet, "Height").unwrap_or(0.0));
    Ok((
        DropInfo { id, master: master_id, name: name.to_string(), width, height, drop_scale: plan.factor, note: plan.note, page_sized: false },
        highest_id,
    ))
}
