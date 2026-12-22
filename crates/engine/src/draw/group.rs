//! Group and ungroup (a group is a `Shape` of `Type` `Group` whose `Shapes` hold its members; a member's cells are in the frame of its group).
//! Members are carried between frames by [`super::lift`].
//!
//! The rules are in `docs/commands/shapes.md`, "Group and Ungroup": the frame and place of a new group, one shape alone,
//! Group on one member, which takes it out as [`super::members::remove_from_group`] does and brings the new group to the front,
//! and Ungroup, which leaves a connector glued to the group a plain point. A shape
//! with a data graphic is ungrouped as `docs/commands/data.md`, "Data graphics on shapes", says (`release_groups`,
//! `data_graphic::keep_icon_numbers`). Neither command routes a connector again or changes a `Connect` row: glue is by `ID`, and a formula that
//! reaches a member by `Sheet.<id>` or `PAR(PNT(...))` finds it where it is.

pub mod convert_group;
pub mod group_drop;

pub(super) mod lift;
pub(super) mod local;
pub(super) mod members;
pub(super) mod nested;
pub(super) mod refit;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::{
    Cell, CellAddr, CellName, Connects, Document, Links, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Shape, ShapeList, ShapeRef, ShapeType, Sheet,
    SheetRef,
};

use super::arrange::{Rect, Stack, order_shapes, put_siblings, siblings};
use super::lift::{Affine, Lift, POSE_CELLS, frame_cells, lift};
use super::local::localise_geometry;
use super::members::remove_from_group;
use super::nested::tie_to_group;
use super::read::Reader;
use super::remap::freeze_refs;
use super::route::P;
use super::scan::{self, Scan};
use super::settle::settle_kept;
use super::shapes::unglue_connectors;
use super::{Problem, checked, shape_mut};
use crate::stencil::number_text;

/// The deepest a group may make shapes nest: 90 levels. The model allows 200 (`MAX_SHAPE_DEPTH`), but the reader of a file takes XML 200 elements deep
/// and a level of group costs two (`Shape` and `Shapes`), so a drawing nested past about 98 levels could be saved and not read again.
pub const MAX_GROUP_DEPTH: usize = 90;

/// The most members one `shape.ungroup` takes apart, the members of every group named together: 50,000, as many as one copy holds. The ids a command
/// takes are capped, but one id may name a group of any number of members, and each member is carried, written and worked out.
pub const MAX_UNGROUP_MEMBERS: usize = 50_000;

/// What `shape.group` made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grouped {
    /// The new group's `ID`.
    pub id: u32,
    /// How many shapes it holds directly.
    pub members: usize,
    /// Whether the group was made of one member of a group, which was taken out of it first ((A)).
    pub out_of_group: bool,
}

/// What `shape.ungroup` did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Ungrouped {
    /// How many groups were taken apart.
    pub groups: usize,
    /// The `ID`s of the shapes that were their members, in the order of the drawing.
    pub members: Vec<u32>,
}

/// Where the shapes of lists that had groups replaced by their members went: by the list (as it was named, the path of the shape it is in) the places of
/// the groups in it, in order, with how many members each held.
struct Rebuilt {
    by_list: BTreeMap<Vec<u32>, ListShifts>,
}

/// The groups replaced in one list, by place, with the running total of how many places each moves the shapes after it on (its members less the one
/// place it had): a place's shift is a lookup in the total, not a sum over the groups before it.
struct ListShifts {
    places: Vec<usize>,
    /// `moved_on[i]` is the total for the groups at `places[0..=i]`.
    moved_on: Vec<usize>,
}

impl Rebuilt {
    /// The groups of each list by place, with how many members each holds.
    fn new(by_list: BTreeMap<Vec<u32>, BTreeMap<usize, usize>>) -> Rebuilt {
        let lists = by_list
            .into_iter()
            .map(|(list, groups)| {
                let (mut places, mut moved_on, mut total) = (Vec::with_capacity(groups.len()), Vec::with_capacity(groups.len()), 0_usize);
                for (place, members) in groups {
                    total = total.saturating_add(members.saturating_sub(1));
                    places.push(place);
                    moved_on.push(total);
                }
                (list, ListShifts { places, moved_on })
            })
            .collect();
        Rebuilt { by_list: lists }
    }

    /// How many places the shapes after place `index` of the list `list` moved on, for the groups before it that were replaced by their members: one
    /// search of the places and one read of the running total.
    fn shift(&self, list: &[u32], index: usize) -> usize {
        let Some(shifts) = self.by_list.get(list) else {
            note_work(1);
            return 0;
        };
        // The steps of a binary search of the places: counted, so that a test holds the work to the logarithm and not to the groups before.
        note_work(1 + usize::try_from(usize::BITS - shifts.places.len().leading_zeros()).unwrap_or(usize::MAX));
        let before = shifts.places.partition_point(|place| *place < index);
        before.checked_sub(1).and_then(|last| shifts.moved_on.get(last)).copied().unwrap_or(0)
    }

    /// The path now of the first member of the group that was at `group`: the shapes it was inside moved on for the groups before them in their lists, and
    /// it took the place of the group, after those before it. The other members are this path with their number added to the last place
    /// ([`with_place_on`]). Worked out once for a group, whatever its members.
    fn first_member_path(&self, group: &[u32]) -> Vec<u32> {
        let mut path: Vec<u32> = Vec::with_capacity(group.len());
        for (level, step) in group.iter().enumerate() {
            note_work(1);
            let index = usize::try_from(*step).unwrap_or(usize::MAX);
            let list = group.get(..level).unwrap_or_default();
            path.push(u32::try_from(index.saturating_add(self.shift(list, index))).unwrap_or(u32::MAX));
        }
        path
    }
}

fn note_work(n: usize) {
    crate::tally::draw::group_step(n);
}

/// Which ends of the connectors among `ids` are glued: `(ID, false)` for the begin and `(ID, true)` for the end. One pass over the page's `Connect`
/// rows.
pub(super) fn glued_ends(doc: &Document, page: u32, ids: &HashSet<u32>) -> HashSet<(u32, bool)> {
    let Some(p) = doc.page(page) else { return HashSet::new() };
    p.connects
        .iter()
        .filter(|c| ids.contains(&c.from_sheet))
        .filter_map(|c| match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => Some((c.from_sheet, false)),
            Some("EndX" | "EndY") => Some((c.from_sheet, true)),
            _ => None,
        })
        .collect()
}

/// The points that make the box of a shape in its parent's frame: its four corners carried through its pose, or for a one-dimensional shape its two ends and
/// **nothing else** (the box a `.odg` reader makes of a group counts a line by its two ends, and the writer holds a new group to that
/// box; a route that leaves the box of the ends is no part of the group's frame, so that the session's frame and the reopen's are one).
pub(super) fn parent_points(reader: &Reader<'_>, at: &ShapeRef) -> Vec<P> {
    let sheet = SheetRef::Shape(at.clone());
    if reader.is_one_d(&sheet) {
        let end = |x: &str, y: &str| (reader.number(&sheet, x), reader.number(&sheet, y));
        vec![end("BeginX", "BeginY"), end("EndX", "EndY")]
    } else {
        let pose = reader.pose(&sheet);
        let (w, h) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
        [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].map(|p| pose.up(p)).to_vec()
    }
}

/// The group shape: a pin at the middle of its box, the box's size, and a local pin at the middle by formula. Linked to the root style, as a
/// connector is, so that the group properties it reads (`DisplayMode`, `SelectMode`) are the root style's.
fn group_shape(id: u32, rect: &Rect, members: Vec<Arc<Shape>>) -> Shape {
    let (width, height) = (rect.x1 - rect.x0, rect.y1 - rect.y0);
    let middle = rect.middle();
    let length = |v: f64| Cell::constant(diacraft_doc::Value::from_text(&number_text(v))).with_unit("IN");
    let half = |source: &str, v: f64| Cell::with_formula(source, Some(diacraft_doc::Value::from_text(&number_text(v)))).with_unit("IN");
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, cell) in [
        ("PinX", length(middle.0)),
        ("PinY", length(middle.1)),
        ("Width", length(width)),
        ("Height", length(height)),
        ("LocPinX", half("Width*0.5", width / 2.0)),
        ("LocPinY", half("Height*0.5", height / 2.0)),
    ] {
        sheet.cells.insert(CellName::new(name), cell);
    }
    Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), children: ShapeList::from_vec(members), ..Shape::new(id) }
}

/// The cells to work out after shapes have a new parent: the pose cells of each, the cells it wrote, and the cells of its own that carry a point
/// between frames. `shapes` is each shape's `ID` and where it is now, and `written` the names of the cells written under each, in the same order
/// ([`lift()`] gives them so): one pass, linear in the shapes and the cells.
pub(super) fn reparent_changes(doc: &Document, shapes: &[(u32, ShapeRef)], written: &[Vec<&'static str>]) -> Vec<(SheetRef, CellAddr)> {
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::new();
    for ((_, at), names) in shapes.iter().zip(written) {
        note_work(1 + names.len());
        let sheet = SheetRef::Shape(at.clone());
        changed.extend(POSE_CELLS.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));
        changed.extend(names.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));
        if let Some(shape) = doc.shape(at) {
            changed.extend(frame_cells(&shape.sheet).into_iter().map(|addr| (sheet.clone(), addr)));
        }
    }
    changed
}

/// How many levels of shapes `shape` holds, itself counted: 1 for a shape with no members. Iterative, and no deeper than the model allows.
pub(super) fn levels(shape: &Shape) -> usize {
    let mut deepest = 1_usize;
    // The list being walked, the place of the next shape in it, and the level its shapes are at.
    let mut stack: Vec<(&ShapeList, usize, usize)> = vec![(&shape.children, 0, 2)];
    while let Some(frame) = stack.last_mut() {
        let (list, at, level) = *frame;
        let Some(member) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        deepest = deepest.max(level);
        if level < MAX_SHAPE_DEPTH && !member.children.is_empty() {
            stack.push((&member.children, 0, level + 1));
        }
    }
    deepest
}

// ---- group -----------------------------------------------------------------------------------------------------------------------

/// Whether `shape` is a group that holds no members and is no instance of a master's: what Convert to Group makes of a plain shape ((B)), and what a file may hold.
/// (An instance of a group master with no local members takes its members from the master.)
pub(crate) fn is_memberless_group(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group && shape.children.is_empty() && shape.master.is_none() && shape.master_shape.is_none()
}

/// Whether the one shape named, at `at`, may be grouped by itself: a shape that is neither a group nor a guide. A member of a group is
/// taken out of its group first ((A)).
fn check_alone(doc: &Document, at: &ShapeRef) -> Result<(), Problem> {
    let Some(shape) = doc.shape(at) else { return Err(Problem::failed("the shape went away")) };
    if shape.kind == ShapeType::Group || !shape.children.is_empty() {
        return Err(Problem::bad("a group is not grouped by itself: name another shape with it (a shape named with the group it is in counts once)"));
    }
    if shape.kind == ShapeType::Guide {
        return Err(Problem::bad("a guide is not grouped by itself"));
    }
    Ok(())
}

/// Takes the member `id`, which is at `at`, out of its group as Remove from Group does ((A)), and gives where it went: just above the group it left, or in the
/// place of that group when it had no other member and went with it.
fn take_out(doc: &mut Document, page: u32, id: u32, at: &ShapeRef) -> Result<ShapeRef, Problem> {
    let removed = remove_from_group(doc, page, &[id])?;
    let mut path = at.path.split_last().map(|(_, group)| group.to_vec()).unwrap_or_default();
    if removed.groups.is_empty()
        && let Some(place) = path.last_mut()
    {
        *place = place.checked_add(1).ok_or_else(|| Problem::failed("too many shapes"))?;
    }
    Ok(ShapeRef { owner: at.owner, path })
}

/// Makes a group of the shapes named ((A)), with an `ID` above `above` and above every `ID` on the page.
pub(crate) fn group_shapes(doc: &mut Document, page: u32, ids: &[u32], above: u32) -> Result<Grouped, Problem> {
    let (scan, shapes) = scan::named(doc, page, ids)?;
    let shapes = scan::outermost(shapes);
    // The one member named alone, and where it is: it is taken out of its group before the new one is made.
    let member = match shapes.as_slice() {
        [] => return Err(Problem::bad("a group needs a shape")),
        [(id, only)] => {
            check_alone(doc, only)?;
            (only.path.len() > 1).then(|| (*id, only.clone()))
        }
        _ => None,
    };
    // The `ID` is chosen while the page holds every shape, so that a group that goes with its last member gives its own `ID` to nobody.
    let id = new_id(&scan, above)?;
    let Some((member, at)) = member else { return group_list(doc, page, shapes, id) };
    let now = take_out(doc, page, member, &at)?;
    let made = group_list(doc, page, vec![(member, now)], id)?;
    // The reference application puts the new group in front of everything, not where the group the member left stands: Bring to Front.
    order_shapes(doc, page, &[id], Stack::Front)?;
    Ok(Grouped { out_of_group: true, ..made })
}

/// Makes the group `id` of `shapes`, which are in one list.
fn group_list(doc: &mut Document, page: u32, shapes: Vec<(u32, ShapeRef)>, id: u32) -> Result<Grouped, Problem> {
    let parent: Vec<u32> = shapes.first().and_then(|(_, at)| at.path.split_last().map(|(_, up)| up.to_vec())).unwrap_or_default();
    if shapes.iter().any(|(_, at)| at.path.split_last().map(|(_, up)| up) != Some(parent.as_slice())) {
        return Err(Problem::failed("shapes that are in different groups cannot be grouped together yet"));
    }
    // The group is one level deeper than the members were, and a file holds no shapes nested deeper than the model allows.
    let deepest = shapes.iter().filter_map(|(_, at)| doc.shape(at)).map(|shape| levels(shape)).max().unwrap_or(1);
    if parent.len().saturating_add(1).saturating_add(deepest) > MAX_GROUP_DEPTH {
        return Err(Problem::failed(format!("shapes are nested too deeply to group (at most {MAX_GROUP_DEPTH} levels)")));
    }
    let member_ids: HashSet<u32> = shapes.iter().map(|(id, _)| *id).collect();
    let rect = {
        let reader = Reader::new(doc);
        Rect::of(shapes.iter().flat_map(|(_, at)| parent_points(&reader, at)))?
    };
    for v in [rect.x0, rect.y0, rect.x1, rect.y1] {
        checked("the box of the group", v)?;
    }
    // A guide grouped is in the group's frame, where the formulas of the shapes held to it would read its pin: they are released first, while its pin is
    // the page's, and stay where they are.
    let guides: HashSet<u32> =
        shapes.iter().filter(|(_, at)| doc.shape(at).is_some_and(|s| s.kind == diacraft_doc::ShapeType::Guide)).map(|(id, _)| *id).collect();
    crate::snap::hold::release_holders(doc, page, &guides, &HashSet::new())?;
    // The members' cells go into the group's frame, whose origin is the box's lower-left corner.
    let items: Vec<Lift> = shapes.iter().map(|(id, at)| Lift { id: *id, at: at.clone(), by: Affine::translation(-rect.x0, -rect.y0) }).collect();
    let written = lift(doc, &items, &glued_ends(doc, page, &member_ids))?;
    // The group takes the place of the topmost member.
    let list = siblings(doc, page, &parent).ok_or_else(|| Problem::failed("the list of shapes went away"))?;
    let picked: BTreeSet<usize> = shapes.iter().filter_map(|(_, at)| at.path.last().and_then(|i| usize::try_from(*i).ok())).collect();
    let top = picked.last().copied().unwrap_or(0);
    let members: Vec<Arc<Shape>> = list.iter().enumerate().filter(|(i, _)| picked.contains(i)).map(|(_, s)| Arc::clone(s)).collect();
    let group = Arc::new(group_shape(id, &rect, members));
    let mut rebuilt: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
    let mut group_at = 0_usize;
    for (i, shape) in list.iter().enumerate() {
        if i == top {
            group_at = rebuilt.len();
            rebuilt.push(Arc::clone(&group));
        }
        if !picked.contains(&i) {
            rebuilt.push(Arc::clone(shape));
        }
    }
    put_siblings(doc, page, &parent, ShapeList::from_vec(rebuilt))?;
    // The cells to work out: the group's own, and what moved into it.
    let mut path = parent.clone();
    path.push(u32::try_from(group_at).map_err(|_| Problem::failed("too many shapes"))?);
    let group_ref = ShapeRef { owner: Owner::Page(page), path };
    let moved: Vec<(u32, ShapeRef)> =
        (0..shapes.len()).map(|k| (shapes.get(k).map_or(0, |(id, _)| *id), group_ref.child(u32::try_from(k).unwrap_or(u32::MAX)))).collect();
    // An instance that becomes a member carries its master's geometry itself (so that a reader that does not know
    // the master draws it) and holds its size and its pin as formulas of the group, as a file's nested instance does. The formulas keep
    // the numbers the cells held, so nothing that reads them is worked out again.
    let members: Vec<ShapeRef> = moved.iter().map(|(_, at)| at.clone()).collect();
    localise_geometry(doc, page, &members)?;
    let came_from = ShapeRef { owner: Owner::Page(page), path: parent.clone() };
    let old_parent = if parent.is_empty() { None } else { doc.shape(&came_from).map(|shape| shape.id) };
    tie_to_group(doc, id, &group_ref, &members, old_parent)?;
    let mut changed = reparent_changes(doc, &moved, &written);
    let group_sheet = SheetRef::Shape(group_ref);
    changed.extend(["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].map(|name| (group_sheet.clone(), CellAddr::direct(name))));
    settle_kept(doc, page, &Changes { cells: changed, ..Changes::default() })?;
    Ok(Grouped { id, members: shapes.len(), out_of_group: false })
}

/// The `ID` of a new shape: above every one on the page and above `above`; the page has room for one more.
pub(super) fn new_id(scan: &Scan, above: u32) -> Result<u32, Problem> {
    if scan.count >= MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    scan.highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))
}

// ---- ungroup ---------------------------------------------------------------------------------------------------------------------

/// Whether `shape.ungroup` of the shapes named takes nothing apart: every shape with members among them holds only its data graphic's, and there is one. Such a call leaves the
/// drawing as it is and makes one undo step, named "Ungroup".
pub(crate) fn ungroup_takes_nothing_apart(doc: &Document, page: u32, ids: &[u32]) -> Result<bool, Problem> {
    let (_, shapes) = scan::named(doc, page, ids)?;
    let mut graphic = false;
    for (_, at) in scan::outermost(shapes) {
        let Some(shape) = doc.shape(&at) else { continue };
        if shape.children.is_empty() {
            continue;
        }
        if super::data_graphic::only_members(doc, shape) {
            graphic = true;
        } else {
            return Ok(false);
        }
    }
    Ok(graphic)
}

/// Whether one of the shapes named that holds members has a data graphic: the call is then one undo step named "Ungroup", whether it takes the shape apart
/// (it held members of its own besides the graphic's) or leaves it as it is.
pub(crate) fn ungroup_names_a_graphic(doc: &Document, page: u32, ids: &[u32]) -> Result<bool, Problem> {
    let (_, shapes) = scan::named(doc, page, ids)?;
    let graphic = scan::outermost(shapes)
        .into_iter()
        .filter_map(|(_, at)| doc.shape(&at))
        .any(|shape| !shape.children.is_empty() && super::data_graphic::has_graphic(doc, shape));
    Ok(graphic)
}

/// Takes apart the groups among the shapes named. A shape named that holds no members is left alone; when none holds any the document
/// is not touched, and the call is refused in words if one of them is a group with no members. A shape whose only members are its data graphic's is left
/// as it is; one that holds members of its own besides them is taken apart with them, and its graphic's members stay shapes of the page.
pub(crate) fn ungroup_shapes(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Ungrouped, Problem> {
    let (_, shapes) = scan::named(doc, page, ids)?;
    let (with_members, rest): (Vec<_>, Vec<_>) =
        scan::outermost(shapes).into_iter().partition(|(_, at)| doc.shape(at).is_some_and(|s| !s.children.is_empty()));
    // Asked before the data graphics are set aside: a call that names one of those beside a group with no members still makes its step.
    if with_members.is_empty()
        && let Some((id, _)) = rest.iter().find(|(_, at)| doc.shape(at).is_some_and(|s| is_memberless_group(s)))
    {
        return Err(Problem::bad(format!("shape {id} is a group with no members: there is nothing to ungroup")));
    }
    // A shape whose only members are its data graphic's was no group before its graphic: Ungroup takes nothing apart and leaves it as it is.
    let (_, groups): (Vec<_>, Vec<_>) =
        with_members.into_iter().partition(|(_, at)| doc.shape(at).is_some_and(|s| super::data_graphic::only_members(doc, s)));
    if groups.is_empty() {
        return Ok(Ungrouped::default());
    }
    // A group that holds a shape on a locked layer is not taken apart: its members' cells and the formulas that name it would be rewritten.
    let named: Vec<u32> = groups.iter().map(|(id, _)| *id).collect();
    super::layers::refuse_locked_in_group(doc, page, &named, "ungrouped")?;
    // A group that held members of its own before it got a data graphic is taken apart with the graphic's members among the rest (B).
    if let Some((id, _)) = groups.iter().find(|(_, at)| doc.shape(at).is_some_and(|s| s.master.is_some())) {
        return Err(Problem::failed(format!(
            "shape {id} is an instance of a master, and its members take their cells from it: it cannot be ungrouped yet"
        )));
    }
    // A group inside an instance (`MasterShape` and no `Master`) is as much the master's: the names in its members' inherited formulas are bound by
    // the instance, and would find nothing once they are out of it. Copy refuses the same loss.
    if let Some((id, _)) = groups.iter().find(|(_, at)| doc.shape(at).is_some_and(|s| s.master_shape.is_some())) {
        return Err(Problem::failed(format!(
            "shape {id} is part of a group made from a master, and its members take their cells from it: it cannot be ungrouped yet"
        )));
    }
    // A design container is a group that draws the container's look: taken apart it is no container, so Disband Container is the way out.
    if let Some((id, _)) = groups.iter().find(|(_, at)| doc.shape(at).is_some_and(|s| super::container::is_design_group(s))) {
        return Err(Problem::failed(format!(
            "shape {id} is a container of a design, whose members draw it: it is not ungrouped; use Disband Container (container.disband) to take the frame away and keep what it holds"
        )));
    }
    // One id may name a group of any number of members, so the members are counted, not the ids, before any of them is handled.
    let members = groups.iter().fold(0_usize, |sum, (_, at)| sum.saturating_add(doc.shape(at).map_or(0, |g| g.children.len())));
    if members > MAX_UNGROUP_MEMBERS {
        return Err(Problem::failed(format!(
            "an ungroup takes apart at most {MAX_UNGROUP_MEMBERS} members at a time, and these groups hold {members}: ungroup fewer groups, or the inner ones first"
        )));
    }
    // Each member, with the map that carries its cells out of its group.
    let mut items: Vec<Lift> = Vec::with_capacity(members);
    {
        let reader = Reader::new(doc);
        for (_, at) in &groups {
            let by = Affine::of_pose(&reader.pose(&SheetRef::Shape(at.clone())));
            let members = doc.shape(at).map_or(0, |g| g.children.len());
            for k in 0..members {
                let k = u32::try_from(k).map_err(|_| Problem::failed("too many shapes"))?;
                let member = at.child(k);
                items.push(Lift { id: doc.shape(&member).map_or(0, |s| s.id), at: member, by });
            }
        }
    }
    let member_ids: HashSet<u32> = items.iter().map(|i| i.id).collect();
    let gone: BTreeSet<u32> = groups.iter().map(|(id, _)| *id).collect();
    // The members of a data graphic that a group taken apart held are left shapes of the page, whose icons show what they showed.
    let places: Vec<ShapeRef> = groups.iter().map(|(_, at)| at.clone()).collect();
    super::data_graphic::keep_icon_numbers(doc, page, &places)?;
    // What the page keeps of a group that is going: the formulas that name it, the connectors glued to it and the `Connect` rows that name it.
    let unglued = release_groups(doc, page, &items, &gone)?;
    let written = lift(doc, &items, &glued_ends(doc, page, &member_ids))?;
    // Where each member is once the groups are replaced by their members: known from the rebuild, not found again by `ID`, which a page that holds
    // an `ID` twice would answer with the other shape.
    let counts: Vec<usize> = groups.iter().map(|(_, at)| doc.shape(at).map_or(0, |g| g.children.len())).collect();
    let rebuilt = replace_groups_by_members(doc, page, &groups)?;
    let paths = member_paths(&rebuilt, &groups, &counts);
    let now: Vec<(u32, ShapeRef)> = items.iter().zip(paths).map(|(item, at)| (item.id, at)).collect();
    // A group that was a member of a group leaves its members in that group: the instances among them are tied to it, as `shape.group` ties the members it
    // makes, where the ties to the group that went were made numbers above. The ties keep the numbers, so nothing is worked out again.
    let mut from = 0_usize;
    for ((_, at), count) in groups.iter().zip(&counts) {
        let upto = from.saturating_add(*count);
        let lifted = now.get(from..upto).unwrap_or_default();
        from = upto;
        let Some(parent) = lifted.first().and_then(|(_, first)| first.path.split_last()).filter(|_| at.path.len() > 1) else { continue };
        let parent = ShapeRef { owner: at.owner, path: parent.1.to_vec() };
        let Some(parent_id) = doc.shape(&parent).map(|shape| shape.id) else { continue };
        let members: Vec<ShapeRef> = lifted.iter().map(|(_, member)| member.clone()).collect();
        tie_to_group(doc, parent_id, &parent, &members, None)?;
    }
    // The cells to work out: what was carried, and the ends of the connectors that were glued to a group.
    let changed = reparent_changes(doc, &now, &written).into_iter().chain(unglued_cells(doc, page, &unglued)?).collect();
    let changes = Changes { cells: changed, removed: gone.iter().copied().collect(), ..Changes::default() };
    settle_kept(doc, page, &changes)?;
    Ok(Ungrouped { groups: groups.len(), members: now.iter().map(|(id, _)| *id).collect() })
}

/// What the page keeps of the groups `gone`, which are about to be deleted with the members `items` carried out of them (an ungroup, and the removal of a group's last member from
/// it, the same): a formula of a member (or of anything inside one) that names a group that is going would be worked out against a shape that is not there, and saved
/// naming nothing, so each such cell is the constant of its cached value; a connector glued to a group itself is left with that end a plain point where it was; and no
/// `Connect` row names a group that is gone. It comes before the lift, which leaves a connector's pose cells to their formulas and so must see which still have one. A plain point is
/// then a constant, and is carried out with the cells of the connector, which may be a member. → the `ID`s of the connectors that were glued to a group.
pub(super) fn release_groups(doc: &mut Document, page: u32, items: &[Lift], gone: &BTreeSet<u32>) -> Result<Vec<u32>, Problem> {
    let named: HashSet<u32> = gone.iter().copied().collect();
    freeze_names_of(doc, page, items, &named)?;
    let unglued = unglue_connectors(doc, page, gone)?;
    if let Some(p) = super::page_mut(doc, page) {
        let kept = p.connects.iter().filter(|c| !gone.contains(&c.to_sheet) && !gone.contains(&c.from_sheet)).cloned().collect();
        p.connects = Connects::from_vec(kept);
    }
    // A group that goes keeps no link to data; the members carried out of it keep theirs.
    super::data_linking::forget_shapes(doc, page, gone);
    Ok(unglued)
}

/// The cells of the connectors `unglued` ([`release_groups`]) whose ends were made plain points, which the recalculation is told of. The connectors are anywhere on the page, found by
/// their `ID` as `unglue_connectors` found them, in one walk of it.
pub(super) fn unglued_cells(doc: &Document, page: u32, unglued: &[u32]) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let mut changed = Vec::new();
    if unglued.is_empty() {
        return Ok(changed);
    }
    let wanted: HashSet<u32> = unglued.iter().copied().collect();
    let found = scan::scan(doc, page, &wanted)?;
    for id in unglued {
        if let Some(at) = found.found.get(id) {
            let sheet = SheetRef::Shape(at.clone());
            changed.extend(["BeginX", "BeginY", "EndX", "EndY"].map(|name| (sheet.clone(), CellAddr::direct(name))));
        }
    }
    Ok(changed)
}

/// Makes each cell of the members in `items`, and of everything inside them, whose formula names a shape in `named` the constant of its cached value.
/// Iterative, and no deeper than the model allows; one pass over the members' sheets.
fn freeze_names_of(doc: &mut Document, page: u32, items: &[Lift], named: &HashSet<u32>) -> Result<(), Problem> {
    let mut stack: Vec<ShapeRef> = items.iter().map(|item| item.at.clone()).collect();
    while let Some(at) = stack.pop() {
        let Some(shape) = doc.shape(&at) else { continue };
        note_work(1);
        let (frozen, members) = (freeze_refs(&shape.sheet, named), shape.children.len());
        if !Arc::ptr_eq(&frozen, &shape.sheet) {
            shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("a member went away"))?.sheet = frozen;
        }
        if at.path.len() < MAX_SHAPE_DEPTH {
            for k in 0..members {
                stack.push(at.child(u32::try_from(k).map_err(|_| Problem::failed("too many shapes"))?));
            }
        }
    }
    Ok(())
}

/// Where the members of each group went, in the order of the groups and of the members: `counts[i]` members for `groups[i]`. The path of a group's first
/// member is worked out once for the group (a lookup for each level it is at, however many members it holds); the others are that path with the last
/// place on by one for each.
fn member_paths(rebuilt: &Rebuilt, groups: &[(u32, ShapeRef)], counts: &[usize]) -> Vec<ShapeRef> {
    let mut out: Vec<ShapeRef> = Vec::with_capacity(counts.iter().fold(0_usize, |sum, n| sum.saturating_add(*n)));
    for ((_, at), count) in groups.iter().zip(counts) {
        let first = rebuilt.first_member_path(&at.path);
        for k in 0..*count {
            note_work(1);
            out.push(ShapeRef { owner: at.owner, path: with_place_on(&first, k) });
        }
    }
    out
}

/// `path` with its last place `k` on.
fn with_place_on(path: &[u32], k: usize) -> Vec<u32> {
    let mut path = path.to_vec();
    if let Some(last) = path.last_mut() {
        *last = u32::try_from(usize::try_from(*last).unwrap_or(usize::MAX).saturating_add(k)).unwrap_or(u32::MAX);
    }
    path
}

/// In each list that holds a group named, the group is replaced by its members, in its place and in their order. Each list is rebuilt once, the
/// innermost and the latest first: a list inside a shape is found by the shape's place, which an earlier list's change would move.
fn replace_groups_by_members(doc: &mut Document, page: u32, groups: &[(u32, ShapeRef)]) -> Result<Rebuilt, Problem> {
    // The groups of each list by place, with how many members each holds.
    let mut by_list: BTreeMap<Vec<u32>, BTreeMap<usize, usize>> = BTreeMap::new();
    for (_, at) in groups {
        if let Some((last, up)) = at.path.split_last() {
            let members = doc.shape(at).map_or(0, |g| g.children.len());
            by_list.entry(up.to_vec()).or_default().insert(usize::try_from(*last).unwrap_or(usize::MAX), members);
        }
    }
    for (parent, places) in by_list.iter().rev() {
        let list = siblings(doc, page, parent).ok_or_else(|| Problem::failed("the list of shapes went away"))?;
        let mut rebuilt: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
        for (i, shape) in list.iter().enumerate() {
            if places.contains_key(&i) {
                rebuilt.extend(shape.children.iter().cloned());
            } else {
                rebuilt.push(Arc::clone(shape));
            }
        }
        if rebuilt.len() > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        put_siblings(doc, page, parent, ShapeList::from_vec(rebuilt))?;
    }
    Ok(Rebuilt::new(by_list))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/group/tests.rs"]
mod tests;
