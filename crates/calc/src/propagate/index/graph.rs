//! The readers of one page: see `docs/recalculation.md`, "The reader index".

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use diacraft_doc::SheetRef;

use crate::propagate::affected::{Found, Key, KeyCell};

use super::Entry;

/// The readers of one page: see `docs/recalculation.md`, "The reader index".
#[derive(Debug, Default)]
pub(crate) struct Graph {
    /// The readers of a cell through a qualified reference, a frame function or a `Connect` row, by the cell they read.
    pub(crate) cross: HashMap<Key, Vec<Entry>>,
    /// The readers of cells their text does not name.
    pub(crate) dynamic: Vec<Entry>,
    /// The readers with a qualified reference that finds no sheet.
    pub(crate) dangling: Vec<Entry>,
    contributions: HashMap<SheetRef, Contribution>,
    /// The places of the keys of `cross`, by the sheet they are on: what [`Graph::readers_into`] looks up, so that it costs the keys of the one sheet and not every key of the page (
    /// a drop wrote rows on the shapes of the drop before, and each sheet with rows gained made a pass over the whole graph). Within the charge of the entries, which is far more than an entry and
    /// its key hold.
    targets: HashMap<SheetRef, HashSet<KeyCell>>,
    /// What the graph is charged, as accounted.
    pub(crate) bytes: u64,
    /// The `ID`s that `Connect` rows of the page name and that no shape of the page held when the graph was made: a shape added later with one of them may be that shape, and the
    /// entries of its row are then the walk's to make. As many as the page's rows at most.
    pub(super) connects_unfound: HashSet<u32>,
}

/// What one sheet put in the graph: where, so that it can be taken out.
#[derive(Debug)]
struct Contribution {
    keys: Vec<Key>,
    dynamic: bool,
    pub(super) dangling: bool,
    pub(super) bytes: u64,
}

impl Graph {
    /// Puts what a sheet found in the graph.
    pub(super) fn install(&mut self, sheet: &SheetRef, found: Found) {
        let Found { cross, dynamic, dangling, bytes } = found;
        if cross.is_empty() && dynamic.is_empty() && dangling.is_empty() {
            self.bytes = self.bytes.saturating_add(bytes);
            return;
        }
        let mut contribution = Contribution { keys: Vec::new(), dynamic: !dynamic.is_empty(), dangling: !dangling.is_empty(), bytes };
        let mut placed: HashSet<Key> = HashSet::new();
        for (key, reader, ord) in cross {
            if placed.insert(key.clone()) {
                contribution.keys.push(key.clone());
            }
            self.insert_cross(key, Entry::new(ord, reader));
        }
        for (reader, ord) in dynamic {
            insert_sorted(&mut self.dynamic, Entry::new(ord, reader));
        }
        for (reader, ord, named, members_only) in dangling {
            insert_sorted(&mut self.dangling, Entry { named, members_only, ..Entry::new(ord, reader) });
        }
        self.bytes = self.bytes.saturating_add(bytes);
        self.contributions.insert(sheet.clone(), contribution);
    }

    /// Puts the `Connect` rows' entries in the graph, after the sheets' (they are not any sheet's to take out: a change to them makes the graph again), with the `ID`s the rows named and
    /// the page did not hold.
    pub(super) fn install_connects(&mut self, (found, unfound): (Found, HashSet<u32>)) {
        for (key, reader, ord) in found.cross {
            self.insert_cross(key, Entry::new(ord, reader));
        }
        self.bytes = self.bytes.saturating_add(found.bytes);
        self.connects_unfound = unfound;
    }

    /// Puts an entry under `key`, where a walk would have listed it, and notes the key under its sheet.
    fn insert_cross(&mut self, key: Key, entry: Entry) {
        let list = match self.cross.entry(key) {
            std::collections::hash_map::Entry::Occupied(found) => found.into_mut(),
            std::collections::hash_map::Entry::Vacant(free) => {
                let (sheet, place) = free.key();
                self.targets.entry(sheet.clone()).or_default().insert(place.clone());
                // Most cells are read by one formula: room for one, and for a list that grows the doubling that a `Vec` does.
                free.insert(Vec::with_capacity(1))
            }
        };
        insert_sorted(list, entry);
    }

    /// Takes out what the sheet put in the graph. → what it was charged.
    pub(super) fn remove(&mut self, sheet: &SheetRef) -> u64 {
        let Some(contribution) = self.contributions.remove(sheet) else { return 0 };
        for key in &contribution.keys {
            let Some(list) = self.cross.get_mut(key) else { continue };
            remove_sheet(list, sheet);
            if list.is_empty() {
                self.cross.remove(key);
                let (target, place) = key;
                if let Some(places) = self.targets.get_mut(target) {
                    places.remove(place);
                    if places.is_empty() {
                        self.targets.remove(target);
                    }
                }
            }
        }
        if contribution.dynamic {
            remove_sheet(&mut self.dynamic, sheet);
        }
        if contribution.dangling {
            remove_sheet(&mut self.dangling, sheet);
        }
        self.bytes = self.bytes.saturating_sub(contribution.bytes);
        contribution.bytes
    }

    /// The sheets that read a cell of `target` through another sheet's formula (not by a `Connect` row, which names no row): the keys on `target` are looked up, and no other.
    pub(super) fn readers_into(&self, target: &SheetRef) -> Vec<SheetRef> {
        let mut out: Vec<SheetRef> = Vec::new();
        for place in self.targets.get(target).into_iter().flatten() {
            if let Some(entries) = self.cross.get(&(target.clone(), place.clone())) {
                out.extend(entries.iter().filter(|e| e.phase() == 0).map(|e| e.reader.0.clone()));
            }
        }
        out
    }
}

/// Where a sheet is in a walk of the page: the page's own sheet first, then the shapes group before member (their paths, in order).
fn rank(sheet: &SheetRef) -> (u8, &[u32]) {
    match sheet {
        SheetRef::Page(_) => (0, &[]),
        SheetRef::Shape(at) => (1, at.path.as_slice()),
        _ => (2, &[]),
    }
}

/// What the entries of a list are grouped by: the phase and, in phase 0, the sheet. The entries of a sheet are together in a list.
fn class(e: &Entry) -> (u64, (u8, &[u32])) {
    let phase = e.phase();
    (phase, if phase == 0 { rank(&e.reader.0) } else { (0, &[]) })
}

fn compare(a: &Entry, b: &Entry) -> Ordering {
    class(a).cmp(&class(b)).then(a.ord.cmp(&b.ord))
}

/// Puts `entry` where a walk would have listed it, after the entries that are as early.
fn insert_sorted(list: &mut Vec<Entry>, entry: Entry) {
    let at = list.partition_point(|e| compare(e, &entry) != Ordering::Greater);
    list.insert(at, entry);
}

/// Takes out the entries of the sheet `sheet` (phase 0), which are together.
fn remove_sheet(list: &mut Vec<Entry>, sheet: &SheetRef) {
    let probe = (0_u64, rank(sheet));
    let from = list.partition_point(|e| class(e) < probe);
    let to = list.partition_point(|e| class(e) <= probe);
    list.drain(from..to);
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/propagate/index/graph/probes.rs"]
mod probes;
