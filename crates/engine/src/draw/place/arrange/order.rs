//! The drawing order of the shapes of a list, by band, and what comes along with a container that is brought to the front.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{Document, Owner, ShapeList, ShapeRef, SheetRef};
use diacraft_sort::SharedSort as _;

use super::{Stack, put_siblings, siblings, targets};
use crate::draw::Problem;
use crate::draw::container::regroup::with_held;
use crate::draw::read::Reader;

/// `DisplayLevel` -32768: no band.
const RESERVED_BAND: f64 = -32_768.0;

/// Changes the drawing order of shapes. Bring to Front and Bring Forward take what a container or a list holds along, so that a filled container does not cover it; Send to Back
/// and Send Backward move the shapes named alone. → how many shapes changed place; when none did the document is not touched.
pub(crate) fn order_shapes(doc: &mut Document, page: u32, ids: &[u32], to: Stack) -> Result<usize, Problem> {
    let named = named(doc, page, ids)?;
    let going = match to {
        Stack::Front | Stack::Forward => with_held(doc, page, named, "reordered")?,
        Stack::Back | Stack::Backward => named,
    };
    reorder(doc, page, &going, to)
}

/// [`order_shapes`] for the shapes named and nothing they hold.
pub(in crate::draw) fn order_alone(doc: &mut Document, page: u32, ids: &[u32], to: Stack) -> Result<usize, Problem> {
    let named = named(doc, page, ids)?;
    reorder(doc, page, &named, to)
}

/// The shapes `ids` of the page and where each is.
fn named(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    Ok(targets(doc, &Reader::new(doc), page, ids)?.into_iter().map(|t| (t.id, t.at)).collect())
}

/// Moves the shapes `going` in the lists they are in. → how many changed place.
fn reorder(doc: &mut Document, page: u32, going: &[(u32, ShapeRef)], to: Stack) -> Result<usize, Problem> {
    // The positions picked in each list: the page's part (parent path empty) or a group's members.
    let mut lists: BTreeMap<Vec<u32>, BTreeSet<usize>> = BTreeMap::new();
    for (_, at) in going {
        if let Some((last, parent)) = at.path.split_last() {
            lists.entry(parent.to_vec()).or_default().insert(usize::try_from(*last).unwrap_or(usize::MAX));
        }
    }
    // The deepest lists first: reordering a list changes the places of its members, which are on the way to the lists inside them.
    let mut lists: Vec<(Vec<u32>, BTreeSet<usize>)> = lists.into_iter().collect();
    lists.shared_sort_by_key(|(parent, _)| std::cmp::Reverse(parent.len()));
    let mut moved = 0_usize;
    for (parent, picked) in lists {
        let Some(list) = siblings(doc, page, &parent) else { continue };
        let bands = bands_of(doc, page, &parent, list.len());
        let selected: Vec<bool> = (0..list.len()).map(|i| picked.contains(&i)).collect();
        let new_order = restack(&selected, &bands, to);
        let changed = new_order.iter().enumerate().filter(|(place, was)| selected.get(**was) == Some(&true) && place != *was).count();
        if changed == 0 {
            continue;
        }
        let reordered: ShapeList = new_order.iter().filter_map(|was| list.get(*was).cloned()).collect();
        put_siblings(doc, page, &parent, reordered)?;
        moved = moved.saturating_add(changed);
    }
    Ok(moved)
}

/// The band of each of the `len` shapes of a list (`None` for the reserved -32768), by inheritance.
#[expect(clippy::cast_possible_truncation, reason = "the level is rounded and clamped to -1e9 to 1e9 (0 for a non-number)")]
fn bands_of(doc: &Document, page: u32, parent: &[u32], len: usize) -> Vec<Option<i64>> {
    let reader = Reader::new(doc);
    (0..len)
        .map(|i| {
            let mut path = parent.to_vec();
            path.push(u32::try_from(i).unwrap_or(u32::MAX));
            let level = reader.number(&SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path }), "DisplayLevel").round();
            if level == RESERVED_BAND { None } else { Some(level.clamp(-1.0e9, 1.0e9) as i64) }
        })
        .collect()
}

/// The new order of a list of `selected.len()` shapes: for each place, bottom first, the place the shape there had. `bands` is each shape's band
/// (`None` for none).
pub(super) fn restack(selected: &[bool], bands: &[Option<i64>], to: Stack) -> Vec<usize> {
    let n = selected.len();
    match to {
        Stack::Front => to_front(selected, bands),
        // The back is the front of the list turned over, with the bands negated so that "lower" is "higher".
        Stack::Back => {
            let turned_selected: Vec<bool> = selected.iter().rev().copied().collect();
            let turned_bands: Vec<Option<i64>> = bands.iter().rev().map(|b| b.map(|b| -b)).collect();
            to_front(&turned_selected, &turned_bands).into_iter().rev().map(|i| n.saturating_sub(1).saturating_sub(i)).collect()
        }
        Stack::Forward => step(selected, bands, true),
        Stack::Backward => step(selected, bands, false),
    }
}

/// Each selected shape goes just before the first shape after it with a higher band (the end of the list when there is none), the selected ones
/// that go to one place in the order they had. One pass over the list and a sort of the selected.
fn to_front(selected: &[bool], bands: &[Option<i64>]) -> Vec<usize> {
    let n = selected.len();
    // The first later shape with a higher band, for each shape: a stack of the shapes to the right that nothing nearer is higher than.
    let mut limit = vec![n; n];
    let mut stack: Vec<usize> = Vec::new();
    for i in (0..n).rev() {
        let Some(Some(band)) = bands.get(i) else { continue };
        while let Some(top) = stack.last() {
            if bands.get(*top).copied().flatten().is_some_and(|b| b <= *band) {
                stack.pop();
            } else {
                break;
            }
        }
        if let (Some(top), Some(slot)) = (stack.last(), limit.get_mut(i)) {
            *slot = *top;
        }
        stack.push(i);
    }
    let mut going: Vec<(usize, usize)> =
        (0..n).filter(|i| selected.get(*i) == Some(&true)).map(|i| (limit.get(i).copied().unwrap_or(n), i)).collect();
    going.sort_unstable();
    let mut out = Vec::with_capacity(n);
    let mut next = 0;
    for place in 0..=n {
        while let Some((limit, i)) = going.get(next) {
            if *limit != place {
                break;
            }
            out.push(*i);
            next += 1;
        }
        if place < n && selected.get(place) != Some(&true) {
            out.push(place);
        }
    }
    out
}

/// Each selected shape moves one place up (or down) past a neighbour that is not selected and not in the way of its band; the ones nearest the end
/// go first, so a block moves as a block and a block at the end stays.
fn step(selected: &[bool], bands: &[Option<i64>], up: bool) -> Vec<usize> {
    let n = selected.len();
    let mut order: Vec<usize> = (0..n).collect();
    let band = |shape: usize| bands.get(shape).copied().flatten();
    let blocked = |mover: usize, other: usize| match (band(mover), band(other)) {
        (Some(m), Some(o)) => {
            if up {
                o > m
            } else {
                o < m
            }
        }
        _ => false,
    };
    let places: Vec<usize> = if up { (0..n.saturating_sub(1)).rev().collect() } else { (1..n).collect() };
    for place in places {
        let neighbour = if up { place.saturating_add(1) } else { place.saturating_sub(1) };
        let (Some(mover), Some(other)) = (order.get(place).copied(), order.get(neighbour).copied()) else { continue };
        if selected.get(mover) == Some(&true) && selected.get(other) != Some(&true) && !blocked(mover, other) {
            order.swap(place, neighbour);
        }
    }
    order
}
