//! **Varieties**: the plants of one page whose `Variety` texts are equal (trimmed, letter case aside) share their spacing, sowing date, germination days and tint.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Cell, Value};

use super::parts::{DEFAULT_TINT, Held, PageParts, Plant};
use super::{Cells, MAX_VARIETIES, Varieties, Variety};
use crate::schedule::parts::{prop, user};

/// The 12 colours a variety gets (ours: dark enough to read as the name of the variety on white paper). None is the files' default.
pub(super) const TINTS: [[u8; 3]; 12] = [
    [178, 34, 52],
    [31, 97, 141],
    [125, 60, 152],
    [168, 90, 0],
    [17, 118, 110],
    [173, 20, 87],
    [69, 90, 159],
    [109, 76, 65],
    [85, 107, 0],
    [0, 100, 122],
    [78, 52, 46],
    [55, 71, 79],
];

/// The plants of a page grouped as varieties (indexes into `plants`), each group's plants and the groups in the page's order. A plant with no name is a variety of its own.
pub(super) fn groups(plants: &[Plant]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut named: HashMap<&str, usize> = HashMap::new();
    for (at, plant) in plants.iter().enumerate() {
        if plant.key.is_empty() {
            out.push(vec![at]);
            continue;
        }
        let group = *named.entry(plant.key.as_str()).or_insert_with(|| {
            out.push(Vec::new());
            out.len() - 1
        });
        if let Some(list) = out.get_mut(group) {
            list.push(at);
        }
    }
    out
}

/// The varieties of a page as the Planting Key reads them: at most [`MAX_VARIETIES`], each from its first plant.
pub(super) fn list(parts: &PageParts) -> Varieties {
    let all = groups(&parts.plants);
    let more = all.len().saturating_sub(MAX_VARIETIES);
    let list = all
        .iter()
        .take(MAX_VARIETIES)
        .filter_map(|group| {
            let first = parts.plants.get(*group.first()?)?;
            Some(Variety {
                name: first.name.clone(),
                tint: first.tint_rgb(),
                spacing: first.spacing_inches(),
                spacing_unit: first.spacing.as_ref().and_then(Held::length_unit),
                sown: first.sown_date(),
                germination: first.germination(),
                window: first.window(),
                first_plant: first.id,
                plants: u32::try_from(group.len()).unwrap_or(u32::MAX),
            })
        })
        .collect();
    Varieties { list, more, cut: parts.cut }
}

/// The four data rows of a variety, in the order they are named.
fn rows(plant: &Plant) -> [(&'static str, Option<&Held>); 4] {
    [("Spacing", plant.spacing.as_ref()), ("Sown", plant.sown.as_ref()), ("GermMin", plant.germ_min.as_ref()), ("GermMax", plant.germ_max.as_ref())]
}

/// Whether two plants hold another value in a shared row (the tint among them).
fn differ(a: &Plant, b: &Plant) -> bool {
    a.spacing != b.spacing || a.sown != b.sown || a.germ_min != b.germ_min || a.germ_max != b.germ_max || a.tint != b.tint
}

/// The cell a value is written as: the same text and unit, as a constant. The unit is shared, not copied.
fn cell_of(held: &Held) -> Cell {
    let mut cell = Cell::constant(Value::from_text(&held.text));
    cell.unit.clone_from(&held.unit);
    cell
}

/// `#rrggbb`.
fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

/// Shares the values of each variety of a page after an edit: `now` is the page the edit made, `was` the page as the edit found it. A plant is never given a row it does
/// not hold. Returns whether there are more varieties than the rules read.
pub(super) fn share(now: &PageParts, was: &PageParts, cells: &mut Cells) -> bool {
    let before: HashMap<u32, &Plant> = was.plants.iter().map(|p| (p.id, p)).collect();
    let all = groups(&now.plants);
    let over = all.len() > MAX_VARIETIES;
    let members: Vec<Vec<&Plant>> = all.iter().take(MAX_VARIETIES).map(|g| g.iter().filter_map(|k| now.plants.get(*k)).collect()).collect();
    // The tint each variety has now, `None` while it is the files' default. A variety's tint is settled with its values.
    let mut tints: Vec<Option<[u8; 3]>> = Vec::with_capacity(members.len());
    for group in &members {
        // A plant is fresh to its variety when it is new to the page or its name is new to it (rule 2).
        let fresh = |p: &Plant| before.get(&p.id).is_none_or(|old| old.key != p.key);
        // A plant whose shared rows the edit changed is the variety's (rule 1), when the plants of the variety do not all agree: the first in the page's order.
        let agree = group.first().is_some_and(|first| group.iter().all(|other| !differ(first, other)));
        let edited = group.iter().copied().find(|p| !agree && !fresh(p) && before.get(&p.id).is_some_and(|old| differ(old, p)));
        let source = edited.or_else(|| group.iter().copied().find(|p| !fresh(p))).or_else(|| group.first().copied());
        let Some(source) = source else {
            tints.push(None);
            continue;
        };
        for plant in group {
            if plant.id == source.id || !(edited.is_some() || fresh(plant)) {
                continue;
            }
            for ((name, from), (_, to)) in rows(source).into_iter().zip(rows(plant)) {
                if let (Some(from), Some(to)) = (from, to)
                    && from != to
                {
                    cells.put(plant.id, prop(name), cell_of(from));
                }
            }
        }
        let own = |p: &&Plant| Some(p.tint_rgb()).filter(|t| *t != DEFAULT_TINT);
        let chosen = own(&source)
            .filter(|_| edited.is_some())
            .or_else(|| group.iter().filter(|p| !fresh(p)).find_map(own))
            .or_else(|| group.iter().find_map(own));
        tints.push(chosen);
    }
    let mut used: HashSet<[u8; 3]> = tints.iter().flatten().copied().collect();
    for (group, tint) in members.iter().zip(&tints) {
        let tint = tint.unwrap_or_else(|| {
            let next = TINTS.iter().copied().find(|t| !used.contains(t)).unwrap_or(TINTS[0]);
            used.insert(next);
            next
        });
        for plant in group {
            if plant.tint.is_some() && plant.tint_rgb() != tint {
                cells.put(plant.id, user("Tint"), Cell::constant(Value::from_text(&hex(tint))));
            }
        }
    }
    over
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/garden/varieties/tests.rs"]
mod tests;
