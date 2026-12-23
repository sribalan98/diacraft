//! Where the shapes of a list go when the groups in it are replaced by their members (`shape.ungroup`): the lists rebuilt, and the place of each member, known from the rebuild and not
//! searched for again.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Shape, ShapeList, ShapeRef};

use super::note_work;
use crate::draw::Problem;
use crate::draw::arrange::{put_siblings, siblings};

/// Where the shapes of lists that had groups replaced by their members went: by the list (as it was named, the path of the shape it is in) the places of
/// the groups in it, in order, with how many members each held.
pub(super) struct Rebuilt {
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
    pub(super) fn new(by_list: BTreeMap<Vec<u32>, BTreeMap<usize, usize>>) -> Rebuilt {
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
    pub(super) fn first_member_path(&self, group: &[u32]) -> Vec<u32> {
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

/// Where the members of each group went, in the order of the groups and of the members: `counts[i]` members for `groups[i]`. The path of a group's first
/// member is worked out once for the group (a lookup for each level it is at, however many members it holds); the others are that path with the last
/// place on by one for each.
pub(super) fn member_paths(rebuilt: &Rebuilt, groups: &[(u32, ShapeRef)], counts: &[usize]) -> Vec<ShapeRef> {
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
pub(super) fn with_place_on(path: &[u32], k: usize) -> Vec<u32> {
    let mut path = path.to_vec();
    if let Some(last) = path.last_mut() {
        *last = u32::try_from(usize::try_from(*last).unwrap_or(usize::MAX).saturating_add(k)).unwrap_or(u32::MAX);
    }
    path
}

/// In each list that holds a group named, the group is replaced by its members, in its place and in their order. Each list is rebuilt once, the
/// innermost and the latest first: a list inside a shape is found by the shape's place, which an earlier list's change would move.
pub(super) fn replace_groups_by_members(doc: &mut Document, page: u32, groups: &[(u32, ShapeRef)]) -> Result<Rebuilt, Problem> {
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
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/rebuilt/tests.rs"]
mod tests;
