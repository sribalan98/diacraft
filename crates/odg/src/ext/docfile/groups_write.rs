//! The entries of the groups of a page, by the phases of the save: whether a page holds a group, the frames off the box of the members, and the walk of the groups in the file's order.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Page, Shape};

use super::super::items;
use super::super::shell;
use super::{GROUP_FRAME, Gate, Steps, charge_sheet, delta_el, group_native_of, marker_els};
use crate::write::elements::groups::KeptFrame;
use crate::write::{WriteError, elements};

/// What the shared references of one page's walk hold.
struct Refs<'a> {
    page: &'a Page,
    nth: u32,
    named: &'a HashSet<u32>,
    totals: &'a HashMap<&'a str, u32>,
    off: &'a HashMap<*const Shape, KeptFrame>,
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
    let refs = Refs { page, nth, named, totals, off };
    let mut stack: Vec<&Arc<Shape>> = page.shapes.iter().rev().collect();
    while let Some(shape) = stack.pop() {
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
        out.extend(group_entry_for(shape, &refs, count, steps, gate)?);
        stack.extend(shape.children.iter().rev());
    }
    Ok(out)
}

/// One group's item and entry, in the order written: the item of its VSDX data and then its entry, either or both.
fn group_entry_for(shape: &Shape, refs: &Refs<'_>, count: u32, steps: &mut Steps, gate: &mut Gate<'_>) -> Result<Vec<(u32, El)>, WriteError> {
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
    // The links to a master: a group has no style of its own to carry them, so its entry does. **A group that is an instance of a master, or stands for a shape of
    // one, keeps its `ID` too**: it has an entry for its links whatever else it holds, so the `ID` costs it no entry, and a trip through an `.odg` gives it the number it
    // had, as it gives a master's instance that is no group.
    let linked = shape.master.is_some() || shape.master_shape.is_some();
    // **A group the save gives an `ID`** has it in its entry, with `nth` where its name is not its own: the reader finds the entry by the group's place among those of its name.
    let forced = gate.stamped.contains(&(refs.page.id, shape.id));
    if refs.named.contains(&shape.id) || linked || forced {
        attrs.push(("id".to_owned(), shape.id.to_string()));
    }
    if let Some(master) = shape.master {
        attrs.push(("master".to_owned(), master.to_string()));
    }
    if let Some(master_shape) = shape.master_shape {
        attrs.push(("master-shape".to_owned(), master_shape.to_string()));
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
    finish_group_entry(shape, attrs, keyed, linked, refs, steps, gate)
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
        data.is_some() || refs.named.contains(&shape.id) || linked || frame.is_some() || forced || sides.is_some() || !held.is_empty()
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
