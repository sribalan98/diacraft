//! **The repeated block**: a block number in `User.Block`, with the plant's row and column, is the only record of a block. A plant moved by hand, renamed
//! or copied alone leaves it, and a change of the variety's spacing lays the block out again on its own origin, unless it would no longer fit the bed that holds it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use diacraft_units::{Quantity, Unit};

use super::parts::{MAX_BLOCK_NUMBER, PageParts, Plant};
use super::{MAX_BLOCKS, push_once};

/// Two places closer than this, in drawing inches, are one.
const SAME: f64 = 1e-6;

/// A plant's block number, row and column.
pub(super) type Membership = (u32, u32, u32);

/// The least block number no plant of `used` has, after the greatest of them while there is room.
pub(super) fn free_number(used: &BTreeSet<u32>) -> Option<u32> {
    let after = used.iter().next_back().map_or(1, |n| n.saturating_add(1));
    if after <= MAX_BLOCK_NUMBER {
        return Some(after.max(1));
    }
    (1..=MAX_BLOCK_NUMBER).find(|n| !used.contains(n))
}

/// The block membership the plants of a page should have after an edit's moves, renames and copies: only the plants whose cells are to change.
pub(super) fn membership(now: &PageParts, was: &PageParts, notes: &mut Vec<String>) -> Vec<(u32, Membership)> {
    let before: HashMap<u32, &Plant> = was.plants.iter().map(|p| (p.id, p)).collect();
    let mut set: HashMap<u32, Membership> = now.plants.iter().map(|p| (p.id, (p.block, p.row, p.column))).collect();

    // The plants that were in a block and still are: moves and renames.
    let mut held: BTreeMap<u32, Vec<(&Plant, &Plant)>> = BTreeMap::new();
    for plant in &now.plants {
        if let Some(old) = before.get(&plant.id)
            && old.block != 0
            && old.block == plant.block
        {
            held.entry(plant.block).or_default().push((old, plant));
        }
    }
    for members in held.values() {
        let delta = |(old, new): &(&Plant, &Plant)| (new.pin.0 - old.pin.0, new.pin.1 - old.pin.1);
        let moved = |d: (f64, f64)| d.0.abs() > SAME || d.1.abs() > SAME;
        let Some(first) = members.first().map(delta) else { continue };
        // The whole block moved by one distance: the block stays. Otherwise each plant that moved leaves it.
        let block_moved = moved(first) && members.iter().all(|m| (delta(m).0 - first.0).abs() <= SAME && (delta(m).1 - first.1).abs() <= SAME);
        let renamed: HashSet<u32> = members.iter().filter(|(old, new)| old.key != new.key).map(|(_, new)| new.id).collect();
        // Every plant of the block renamed to one name: the block stays, with the new variety.
        let block_renamed = renamed.len() == members.len() && members.iter().all(|(_, new)| Some(&new.key) == members.first().map(|(_, n)| &n.key));
        for pair in members {
            let (_, new) = pair;
            if (!block_moved && moved(delta(pair))) || (!block_renamed && renamed.contains(&new.id)) {
                set.insert(new.id, (0, 0, 0));
            }
        }
    }

    // New plants that carry a block number: a copy of a block is a block of its own, and one plant is no block.
    let numbers_before: BTreeSet<u32> = was.plants.iter().map(|p| p.block).filter(|n| *n != 0).collect();
    let mut copied: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for plant in &now.plants {
        if !before.contains_key(&plant.id) && plant.block != 0 {
            copied.entry(plant.block).or_default().push(plant.id);
        }
    }
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for number in set.values().map(|m| m.0).filter(|n| *n != 0) {
        *counts.entry(number).or_default() += 1;
    }
    let mut used: BTreeSet<u32> = numbers_before.clone();
    used.extend(counts.keys().copied());
    let mut distinct = counts.len();
    for (number, ids) in copied {
        let clashes = numbers_before.contains(&number);
        let alone = if clashes { ids.len() < 2 } else { counts.get(&number).is_none_or(|n| *n < 2) };
        if alone {
            for id in ids {
                set.insert(id, (0, 0, 0));
            }
            continue;
        }
        if !clashes {
            continue;
        }
        let fresh = (distinct < MAX_BLOCKS).then(|| free_number(&used)).flatten();
        let Some(fresh) = fresh else {
            push_once(notes, "A page holds at most 1,024 blocks of plants, and the copies are in none.");
            for id in ids {
                set.insert(id, (0, 0, 0));
            }
            continue;
        };
        used.insert(fresh);
        distinct += 1;
        for id in ids {
            if let Some(m) = set.get_mut(&id) {
                m.0 = fresh;
            }
        }
    }

    now.plants
        .iter()
        .filter_map(|p| {
            let wanted = set.get(&p.id).copied()?;
            (wanted != (p.block, p.row, p.column)).then_some((p.id, wanted))
        })
        .collect()
}

/// The spacing of a plant as a person reads it: in the unit of its row, to two places.
fn spacing_words(plant: &Plant, inches: f64) -> String {
    let unit = plant.spacing.as_ref().and_then(|h| h.length_unit()).unwrap_or(Unit::Inch);
    let shown = Quantity::new(inches, unit).shown();
    let mut text = format!("{shown:.2}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_owned();
    }
    format!("{text} {}", unit.suffix().unwrap_or("in").to_ascii_lowercase())
}

/// The distance between two plants of a block as they stand: from the first plant and one in another column, or else another row. It is the spacing the block was last laid out with,
/// which is not the spacing cell's after a change that did not fit the bed. `None` when no two plants tell it.
fn standing_pitch(first: &Plant, members: &[&Plant]) -> Option<f64> {
    members.iter().find_map(|plant| {
        let columns = f64::from(plant.column) - f64::from(first.column);
        let rows = f64::from(plant.row) - f64::from(first.row);
        let pitch = if columns != 0.0 {
            (plant.pin.0 - first.pin.0) / columns
        } else if rows != 0.0 {
            (first.pin.1 - plant.pin.1) / rows
        } else {
            return None;
        };
        (pitch.is_finite() && pitch > SAME).then_some(pitch)
    })
}

/// Where the plants of each block go after a change of their variety's spacing: each on its block's own origin, the others where they are. A block that would not fit the bed
/// that held it stays, and is said so. `was` is the page as the edit found it.
pub(super) fn relayout(now: &PageParts, was: &PageParts, notes: &mut Vec<String>) -> Vec<(u32, (f64, f64))> {
    let before: HashMap<u32, &Plant> = was.plants.iter().map(|p| (p.id, p)).collect();
    let mut blocks: BTreeMap<u32, Vec<&Plant>> = BTreeMap::new();
    for plant in &now.plants {
        if plant.block != 0 {
            blocks.entry(plant.block).or_default().push(plant);
        }
    }
    let mut moves = Vec::new();
    for members in blocks.values() {
        // A block's only plant stays where it is.
        if members.len() < 2 {
            continue;
        }
        let Some((first, old_first)) = members.iter().find_map(|p| before.get(&p.id).map(|old| (*p, *old))) else { continue };
        let (Some(old), Some(new)) = (old_first.spacing_inches(), first.spacing_inches()) else { continue };
        if (old - new).abs() <= SAME {
            continue;
        }
        // The origin is the place of row 0, column 0, from the first plant of the block and the distance between its plants as they stand. Rows run down the page.
        let pitch = standing_pitch(first, members).unwrap_or(old);
        let origin = (first.pin.0 - f64::from(first.column) * pitch, first.pin.1 + f64::from(first.row) * pitch);
        let targets: Vec<(u32, (f64, f64))> =
            members.iter().map(|p| (p.id, (origin.0 + f64::from(p.column) * new, origin.1 - f64::from(p.row) * new))).collect();
        // The bed is the one that held the centres of all the block's plants before the edit; it must hold the new centres.
        let old_pins: Vec<(f64, f64)> = members.iter().filter_map(|p| before.get(&p.id).map(|o| o.pin)).collect();
        let held = was.beds.iter().find(|bed| old_pins.iter().all(|pin| bed.holds(*pin)));
        if let Some(bed) = held {
            let frame = now.beds.iter().find(|b| b.id == bed.id).unwrap_or(bed);
            if targets.iter().any(|(_, at)| !frame.holds(*at)) {
                let name = if first.name.is_empty() { "unnamed plants" } else { first.name.as_str() };
                push_once(
                    notes,
                    &format!("The block of {name} at {} does not fit the bed. Its plants stay where they are.", spacing_words(first, new)),
                );
                continue;
            }
        }
        moves.extend(
            targets
                .into_iter()
                .zip(members)
                .filter_map(|((id, at), p)| ((at.0 - p.pin.0).abs() > SAME || (at.1 - p.pin.1).abs() > SAME).then_some((id, at))),
        );
    }
    moves
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/garden/blocks/tests.rs"]
mod tests;
