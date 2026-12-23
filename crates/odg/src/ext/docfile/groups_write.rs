//! The entries of the groups of a page, by the phases of the save: whether a page holds a group, the frames off the box of the members, and the walk of the groups in the file's order.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Connect, Page, Shape};

use super::super::items;
use super::super::payload::Glue;
use super::super::shell;
use super::group_entry::{ATTR_WORDS, NO_WORDS};
use super::markers::marker_els;
use super::{GROUP_FRAME, Gate, Steps, charge_sheet, delta_el, group_native_of};
use crate::read::Affine;
use crate::write::elements::groups::{ATTR_CONNECTS, KeptEnds, KeptFrame};
use crate::write::elements::own;
use crate::write::{WriteError, elements};

/// What the shared references of one page's walk hold.
struct Refs<'a> {
    page: &'a Page,
    nth: u32,
    named: &'a HashSet<u32>,
    totals: &'a HashMap<&'a str, u32>,
    off: &'a HashMap<*const Shape, KeptFrame>,
    /// The connections of the page from each of its groups that is a one-dimensional shape.
    glued: HashMap<u32, Vec<&'a Connect>>,
}

/// A group is a shape with members: nested only inside another, so a page whose top level has none holds none.
pub(super) fn page_has_group(page: &Page) -> bool {
    page.shapes.iter().any(|s| !s.children.is_empty())
}

/// The groups whose frame is not the box of their members, which an entry keeps for a group whose name is its own, by the group: one walk of the page, charged.
pub(super) fn frames_off_box(page: &Page, steps: &mut Steps) -> Option<HashMap<*const Shape, KeptFrame>> {
    let mut walked = 0u64;
    let off: HashMap<*const Shape, KeptFrame> =
        elements::groups::frames_off_box(page, &mut walked, steps.left()).into_iter().map(|f| (std::ptr::from_ref(f.shape), f.frame)).collect();
    if !steps.take(walked) {
        return None;
    }
    Some(off)
}

/// Whether the attribute `name` of a group's entry is no data of a flat drawing: the key, the `ID` (the group's `draw:id` says it where another shape names the group) and the frame a package's entry
/// keeps. A flat drawing keeps no frame, and its save says so in its note.
pub(super) fn is_no_data_of_a_flat_file(name: &str) -> bool {
    use crate::write::elements::groups::{ATTR_FRAME, ATTR_MEMBERS_BOX, ATTR_SIDES, ATTR_TURN};
    matches!(name, "page" | "page-nth" | "name" | "nth" | "id") || [ATTR_MEMBERS_BOX, ATTR_FRAME, ATTR_TURN, ATTR_SIDES].contains(&name)
}

/// The `ID`s of the groups of `page` whose entries are asked for the number: something names the group, or the save gives it its `ID`.
pub(super) fn asked_ids(page: &Page, steps: &mut Steps, gate: &Gate<'_>) -> HashSet<u32> {
    let mut asked = super::named_ids(page, gate.glue.of(page.id), steps);
    asked.extend(gate.stamped.iter().filter(|(on, _)| *on == page.id).map(|(_, id)| *id));
    asked
}

/// The connections of `page` from each of its groups that is a one-dimensional shape, by the group: one pass of its groups and one of its connections, each a step, and none of them for a page whose
/// connections are none.
fn glued_groups<'a>(page: &'a Page, steps: &mut Steps) -> HashMap<u32, Vec<&'a Connect>> {
    let mut out: HashMap<u32, Vec<&Connect>> = HashMap::new();
    if page.connects.is_empty() {
        return out;
    }
    let mut stack: Vec<&Arc<Shape>> = page.shapes.iter().filter(|s| !s.children.is_empty()).collect();
    while let Some(group) = stack.pop() {
        if !steps.take(1_u64.saturating_add(group.children.len() as u64)) {
            return HashMap::new();
        }
        if group.sheet.cell("BeginX").is_some() {
            out.insert(group.id, Vec::new());
        }
        stack.extend(group.children.iter().filter(|s| !s.children.is_empty()));
    }
    if out.is_empty() || !steps.take(page.connects.len() as u64) {
        return HashMap::new();
    }
    for connect in page.connects.iter() {
        if let Some(held) = out.get_mut(&connect.from_sheet) {
            held.push(connect);
        }
    }
    out
}

/// What the ends of the group `shape` are glued to, as its entry says it: `outer` is the map of the groups round it to the page, where the place of an end is what the glue is held to when it is read.
fn glue_tokens(shape: &Shape, connects: &[&Connect], outer: &Affine) -> Option<String> {
    let ends = own::ends(&shape.sheet, outer)?;
    let mut out: Vec<Glue> = Vec::new();
    for c in connects {
        let begin = match c.from_cell.as_deref() {
            Some(cell) if cell.starts_with("Begin") => true,
            Some(cell) if cell.starts_with("End") => false,
            _ => continue,
        };
        let to_cell = c.to_cell.as_deref().unwrap_or_default();
        let (Some(at), false) = (own::place_micro(ends[usize::from(!begin)]), to_cell.is_empty()) else { continue };
        if !out.iter().any(|held| held.begin == begin) {
            out.push(Glue { begin, to_sheet: c.to_sheet, to_part: c.to_part, from_part: c.from_part, to_cell: to_cell.to_owned(), at });
        }
    }
    (!out.is_empty()).then(|| out.iter().map(Glue::token).collect::<Vec<_>>().join(" "))
}

/// The shapes still to look at, the last first, so that the pre-order of the file is the order of the groups.
pub(super) fn collect_group_entries(
    page: &Page,
    nth: u32,
    named: &HashSet<u32>,
    totals: &HashMap<&str, u32>,
    off: &HashMap<*const Shape, KeptFrame>,
    steps: &mut Steps,
    gate: &mut Gate<'_>,
) -> Result<Vec<(u32, El)>, WriteError> {
    let mut out: Vec<(u32, El)> = Vec::new();
    let mut by_name: HashMap<&str, u32> = HashMap::new();
    let refs = Refs { page, nth, named, totals, off, glued: glued_groups(page, steps) };
    let mut stack: Vec<(&Arc<Shape>, Option<Affine>)> = page.shapes.iter().rev().map(|shape| (shape, Some(Affine::IDENTITY))).collect();
    while let Some((shape, outer)) = stack.pop() {
        if !steps.take(1) {
            return Ok(out);
        }
        if shape.children.is_empty() {
            continue;
        }
        if !charge_sheet(steps, &shape.sheet) || !charge_sheet(steps, &shape.sheet) {
            return Ok(out);
        }
        let name = shape.name_u.as_deref().unwrap_or_default();
        let count = {
            let count = by_name.entry(name).or_insert(0);
            *count = count.saturating_add(1);
            *count
        };
        out.extend(group_entry_for((shape, outer.as_ref()), &refs, count, steps, gate)?);
        let inner = outer.and_then(|outer| own::local_to_parent(&shape.sheet).map(|map| own::compose(&outer, &map)));
        stack.extend(shape.children.iter().rev().map(|member| (member, inner)));
    }
    Ok(out)
}

/// One group's item and entry, in the order written: the item of its VSDX data and then its entry, either or both. `outer` is the map of the groups round it to the page.
fn group_entry_for(
    (shape, outer): (&Shape, Option<&Affine>),
    refs: &Refs<'_>,
    count: u32,
    steps: &mut Steps,
    gate: &mut Gate<'_>,
) -> Result<Vec<(u32, El)>, WriteError> {
    let name = shape.name_u.as_deref().unwrap_or_default();
    let mut attrs: Vec<(String, String)> = vec![("page".to_owned(), refs.page.name.to_string())];
    if refs.nth > 1 {
        attrs.push(("page-nth".to_owned(), refs.nth.to_string()));
    }
    attrs.push(("name".to_owned(), name.to_owned()));
    let keyed = !name.is_empty() && refs.totals.get(name) == Some(&1);
    if !keyed {
        attrs.push(("nth".to_owned(), count.to_string()));
    }
    // The name the group was given, when the file holds it under one made for it: the reader gives it back to the group this entry finds by its own name.
    if let Some(names) = given_of(shape, keyed, refs, gate) {
        attrs.push(("given".to_owned(), names.given.to_string()));
    }
    // **An entry holds the group's `ID`**, whatever it is made for: it costs the group no entry, and the reader, which numbers a group with none by its place, gives it the number it had, as a shape whose
    // style carries data of its own has it. (With `nth` where its name is not its own: the reader finds the entry by the group's place among those of its name.)
    // Two models are compared by the numbers something asks for alone: a group with no entry in the file has another number once a shape before it moved, and that is no edit.
    let linked = shape.master.is_some() || shape.master_shape.is_some();
    if !gate.by_name || linked || refs.named.contains(&shape.id) || gate.stamped.contains(&(refs.page.id, shape.id)) {
        attrs.push(("id".to_owned(), shape.id.to_string()));
    }
    // The links to a master: a group has no style of its own to carry them, so its entry does.
    if let Some(master) = shape.master {
        attrs.push(("master".to_owned(), master.to_string()));
    }
    if let Some(master_shape) = shape.master_shape {
        attrs.push(("master-shape".to_owned(), master_shape.to_string()));
    }
    // **The words of its master that the group took away**: a group that shows none has no face words in the file, which is what a group with no text of its own has too, and that one shows its master's.
    if linked && shape.text.is_some() && !elements::groups::holds_text(shape) {
        attrs.push((ATTR_WORDS.to_owned(), NO_WORDS.to_owned()));
    }
    // The frame of a group whose frame is not the box of its members, or that is turned or flipped on the page (with `turn`): kept for every such group, in the entry its name finds, or for a group whose name is not its own in an entry keyed by its place (`nth`).
    let frame = refs.off.get(&std::ptr::from_ref(shape)).copied();
    if let Some(frame) = frame {
        attrs.extend(frame.attrs());
    }
    // The standard glue ids of the group's four first rows, when they are on the four sides in an order of their own: the connectors glued to the group name them, and the reader
    // gives each id back its row. The caller worked them out, for a group of a package that is named and so has this entry.
    let sides = if keyed { gate.work.as_deref().and_then(|work| work.sides.get(&(refs.page.id, shape.id)).copied()) } else { None };
    if let Some(sides) = sides {
        attrs.push((crate::write::elements::groups::ATTR_SIDES.to_owned(), crate::write::elements::groups::sides_text(sides)));
    }
    // The ends of a group that is a one-dimensional shape, whose cells ride in the entry's sheet: where they are in the group, and what they are glued to.
    if let Some(ends) = KeptEnds::of(&shape.sheet) {
        attrs.push(ends.attr());
        let connects = refs.glued.get(&shape.id).map_or(&[][..], Vec::as_slice);
        if let Some(tokens) = outer.and_then(|outer| glue_tokens(shape, connects, outer)) {
            attrs.push((ATTR_CONNECTS.to_owned(), tokens));
        }
    }
    finish_group_entry(shape, attrs, keyed, linked, refs, steps, gate)
}

/// The two names of the group `shape`, when the file holds it under another name than the one it was given and that name is its own (`keyed`).
fn given_of(shape: &Shape, keyed: bool, refs: &Refs<'_>, gate: &Gate<'_>) -> Option<crate::GivenName> {
    gate.given.get(&(refs.page.id, shape.id)).filter(|_| keyed).cloned()
}

/// One group's item and entry once its attributes are known: the item of its VSDX data, its sheet's data, and its deleted-member markers.
fn finish_group_entry(
    shape: &Shape,
    mut attrs: Vec<(String, String)>,
    keyed: bool,
    linked: bool,
    refs: &Refs<'_>,
    steps: &mut Steps,
    gate: &mut Gate<'_>,
) -> Result<Vec<(u32, El)>, WriteError> {
    let mut out: Vec<(u32, El)> = Vec::new();
    // The VSDX data of the group, keyed as its entry is and stamped by its members' names. The item is paired with the group's `ID`, as the group's entry is.
    if let Some(shell) = shell::shape_shell(shape, &diacraft_doc::ShapeType::Group) {
        let keys: Vec<(String, String)> = attrs.iter().filter(|(k, _)| matches!(k.as_str(), "page" | "page-nth" | "name" | "nth")).cloned().collect();
        let members = shape.children.iter().map(|c| c.name_u.as_deref().map(str::to_owned));
        out.push((shape.id, items::group_item(keys, &shell, members)?));
    }
    // `delta_el` makes the element when it holds data or the attributes say something: a group with neither is none.
    let mut native = group_native_of(shape, keyed, gate.model_path());
    // A flat drawing keeps a frame on the group's style and no formula of the frame: such a cell is no data there that the save would refuse to lose, as before this rule.
    if gate.flat_check {
        for name in GROUP_FRAME {
            if let Some(cell) = shape.sheet.cells.get(name) {
                native.cells.insert(diacraft_doc::CellName::new(name), cell.clone());
            }
        }
    }
    // The `ObjType` of 1 that the routing gives each shape a connector joins is no data a person gave the group. A flat drawing has no place for it, and a group with no key
    // of its own has no entry to keep it in: it counts for neither. Any other value, or a formula, is data.
    if (gate.flat_check || !keyed)
        && let Some(cell) = shape.sheet.cells.get("ObjType").filter(|cell| is_routing_mark(cell))
    {
        native.cells.insert(diacraft_doc::CellName::new("ObjType"), cell.clone());
    }
    if gate.face_said.contains(&shape.id) {
        crate::write::elements::groups::block_said_into(&shape.sheet, &mut native);
    }
    let data = delta_el("group", Vec::new(), &shape.sheet, &native, gate)?;
    // The group's deleted-member markers: an entry holds them, whatever else it does.
    let markers = Arc::clone(&gate.markers);
    let held = markers.of(refs.page.id, Some(shape.id));
    // A group with no key of its own keeps an `ID` that a shape names no longer (it would be found by its place): its entry is for data and a link to a master.
    let frame = refs.off.get(&std::ptr::from_ref(shape)).copied();
    let forced = gate.stamped.contains(&(refs.page.id, shape.id));
    let sides = if keyed { gate.work.as_deref().and_then(|work| work.sides.get(&(refs.page.id, shape.id)).copied()) } else { None };
    let wanted = if keyed {
        given_of(shape, keyed, refs, gate).is_some()
            || data.is_some()
            || refs.named.contains(&shape.id)
            || linked
            || frame.is_some()
            || forced
            || sides.is_some()
            || !held.is_empty()
    } else {
        data.is_some() || linked || frame.is_some() || forced || !held.is_empty()
    };
    if wanted {
        let mut entry = data.unwrap_or_else(|| super::el("group", Vec::new(), Vec::new()));
        attrs.append(&mut entry.attrs);
        entry.attrs = attrs;
        entry.children.extend(marker_els(held, steps, gate)?);
        out.push((shape.id, entry));
    }
    Ok(out)
}

/// Whether `cell`, an `ObjType`, is the mark of a placeable shape as the routing writes it: the number 1 with no formula.
fn is_routing_mark(cell: &diacraft_doc::Cell) -> bool {
    matches!(cell.formula, diacraft_doc::FormulaSlot::Absent)
        && cell.error.is_none()
        && cell.value.as_ref().and_then(diacraft_doc::Value::number) == Some(1.0)
}
