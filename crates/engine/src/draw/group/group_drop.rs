//! A shape let go over a group that accepts drops becomes its member.
//!
//! * **Which group** ([`target_at`]): of the groups at the page's top level that hold the pointer inside their box, the front one whose `IsDropTarget` reads 1, when
//!   some shape dragged has `IsDropSource` 1. A plain group in front of it is not looked at, and nor are the groups inside it. A container in front of the group takes the shape,
//!   and the group is not offered.
//! * **What joins** ([`join`]): the shapes of the page's top level with `IsDropSource` 1 that are no connector, line or guide, in the order they are drawn, as Add to Group adds them
//!   (`draw/group/members.rs`): they draw where they were let go and the group is fitted. What Add to Group refuses (`LockGroup`, a locked layer, a container of a design) is refused
//!   here too: the shapes then only move, and a note says why.
//! * **What never joins**: a paste, a typed position, an arrow key, Align and every command of a program name no group, so none joins. The commands that place shapes
//!   take the group as `into_group`, which the window sends with the drag or the drop.

use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, SheetRef};

use crate::draw::Problem;
use crate::draw::behavior_tab::{Kind, kind_of};
use crate::draw::members::{add_to_group, check_add, is_group};
use crate::draw::protect::split_ungroup;
use crate::draw::read::{Reader, units_per_inch};
use crate::draw::scan;

/// What a drop made of the shapes let go.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Joined {
    /// The group the shapes joined, when some did.
    pub group: Option<u32>,
    /// The `ID`s of the shapes that joined, in drawing order.
    pub ids: Vec<u32>,
    /// Why the shapes that did not join did not, in words (empty when all that were let go joined, or none was asked to).
    pub notes: Vec<String>,
}

/// A point in paper inches, x right and y up.
type P = (f64, f64);

/// Whether a cell of the shape reads 1: its number is not 0, and a cell no sheet on the way holds reads 0.
fn on(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader.is_set(sheet, &CellAddr::direct(name)) && reader.number(sheet, name) != 0.0
}

/// Whether the quadrilateral `corners`, in the order round it, holds `p`, on its edge too. One with no area holds nothing.
fn holds(corners: &[P; 4], p: P) -> bool {
    let area: f64 = (0..4).map(|i| corners[i].0 * corners[(i + 1) % 4].1 - corners[(i + 1) % 4].0 * corners[i].1).sum();
    if area.abs() < f64::EPSILON || !area.is_finite() {
        return false;
    }
    let sides = (0..4).map(|i| {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
    });
    let (mut below, mut above) = (false, false);
    for cross in sides {
        below |= cross < 0.0;
        above |= cross > 0.0;
    }
    !(below && above)
}

/// The shapes of `ids` that may join the group `group`: on the page's top level, no connector, line or guide, not the group itself, with `IsDropSource` 1. In drawing order.
fn eligible(doc: &Document, page: u32, group: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let (_, found) = scan::named(doc, page, ids)?;
    let reader = Reader::new(doc);
    let mut joining: Vec<(u32, u32)> = found
        .into_iter()
        .filter(|(id, at)| *id != group && at.path.len() == 1)
        .filter(|(_, at)| matches!(kind_of(&reader, at), Kind::Box | Kind::Group) && on(&reader, &SheetRef::Shape(at.clone()), "IsDropSource"))
        .filter_map(|(id, at)| at.path.first().map(|place| (*place, id)))
        .collect();
    joining.sort_unstable();
    joining.dedup();
    Ok(joining.into_iter().map(|(_, id)| id).collect())
}

/// The group a shape let go with the pointer at `at` (paper inches on page `page`) joins, if one: the front group at the page's top level that holds the pointer in its box and
/// whose `IsDropTarget` reads 1, when some shape of `ids` may join it. With no `ids` (a master that is being dropped) any such group is the one. A container in
/// front of it takes the shape instead.
pub fn target_at(doc: &Document, page: u32, ids: &[u32], at: P) -> Option<u32> {
    let list = &doc.page(page)?.shapes;
    let reader = Reader::new(doc);
    let k = units_per_inch(doc, page);
    let point = (at.0 * k, at.1 * k);
    let may_hold_containers = crate::draw::page_index::ask(|index| index.may_hold_containers(doc, page));
    let dragged: std::collections::HashSet<u32> = ids.iter().copied().collect();
    for (i, shape) in list.iter().enumerate().rev() {
        if dragged.contains(&shape.id) {
            continue;
        }
        let place = u32::try_from(i).ok()?;
        let place = ShapeRef { owner: Owner::Page(page), path: vec![place] };
        let sheet = SheetRef::Shape(place.clone());
        let group = is_group(shape);
        if !group && !may_hold_containers {
            continue;
        }
        if !holds(&reader.corners(&place), point) {
            continue;
        }
        if group && on(&reader, &sheet, "IsDropTarget") {
            // No shape named: a master being dropped, which does not exist yet. The drop says at its release whether the shape it makes can join.
            let joins = ids.is_empty() || eligible(doc, page, shape.id, ids).is_ok_and(|joining| !joining.is_empty());
            return joins.then_some(shape.id);
        }
        if may_hold_containers && crate::draw::container::holds_members(&reader, Some(place)) {
            return None;
        }
    }
    None
}

/// What `into_group` asks that cannot be done, as a note: the words of the first thing in the way.
fn why_not(doc: &Document, page: u32, group: u32, ids: &[u32]) -> Result<Option<String>, Problem> {
    let (_, found) = scan::named(doc, page, &[group])?;
    let Some((_, at)) = found.into_iter().next() else { return Ok(Some(format!("page {page} has no shape {group}"))) };
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    if !is_group(doc.shape(&at).ok_or_else(|| Problem::failed("the group went away"))?) {
        return Ok(Some(format!("shape {group} is not a group, so shapes dropped on it only moved")));
    }
    if !on(&reader, &sheet, "IsDropTarget") {
        return Ok(Some(format!("group {group} does not accept dropped shapes (IsDropTarget is 0), so the shapes dropped on it only moved")));
    }
    if at.path.len() != 1 {
        return Ok(Some(format!("group {group} is inside another group, so the shapes dropped on it only moved")));
    }
    if eligible(doc, page, group, ids)?.is_empty() {
        return Ok(Some("no shape dropped has IsDropSource 1, so the shapes only moved".to_owned()));
    }
    let (free, passed) = split_ungroup(doc, page, &[group])?;
    if free.is_empty()
        && let Some(words) = crate::draw::protect::passed_words(&passed, "joined by the shapes dropped on it")
    {
        return Ok(Some(words));
    }
    Ok(None)
}

/// Puts the shapes `ids` that were let go over the group `group` of page `page` into it, as Add to Group does, those with `IsDropSource` 1 only. The shapes that cannot join only
/// moved, and the answer says why. A group that does not accept drops, or none of whose drops can join, joins nothing and is no error.
pub fn join(doc: &mut Document, page: u32, group: u32, ids: &[u32]) -> Result<Joined, Problem> {
    if let Some(words) = why_not(doc, page, group, ids)? {
        return Ok(Joined { notes: vec![words], ..Joined::default() });
    }
    let joining = eligible(doc, page, group, ids)?;
    // What Add to Group refuses before it writes anything is a note: the shapes stay where they were let go.
    if let Err(problem) = check_add(doc, page, group, &joining) {
        return Ok(Joined { notes: vec![format!("the shapes were not added to group {group}: {}", problem.message)], ..Joined::default() });
    }
    let ids = add_to_group(doc, page, group, &joining)?;
    Ok(Joined { group: Some(group), ids, notes: Vec::new() })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/group_drop/tests.rs"]
mod tests;
