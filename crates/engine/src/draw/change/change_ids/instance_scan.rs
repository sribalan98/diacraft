//! What decides, in the one walk of a level, whether `<stem>.<ID>` reads a changed shape with no name of its own (R67 step 3): it does when no shape holds the whole name `<stem>.<ID>`
//! (step 1) and none is named `<stem>` with that `ID` (step 2), and no instance the change leaves alone comes before it with the same stem and `ID`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Shape};
use diacraft_sort::SharedSort as _;

use super::level::Level;
use super::{Changed, Instance};

/// What decides, in the one walk of a level, whether `<stem>.<ID>` reads a changed shape with no name of its own (R67 step 3): it does when no shape holds the whole name `<stem>.<ID>`
/// (step 1) and none is named `<stem>` with that `ID` (step 2), and no instance the change leaves alone comes before it with the same stem and `ID`.
pub(super) struct InstanceScan<'d> {
    doc: &'d Document,
    /// The stem and the old `ID` of each changed instance.
    wanted: HashSet<(Arc<str>, u32)>,
    /// The whole names `<stem>.<ID>` of those, and the pair each is made of.
    wholes: HashMap<Arc<str>, (Arc<str>, u32)>,
    /// The places of the changed shapes: they were what their old names say, and are not read as they are now.
    moved: HashSet<u32>,
    /// The pairs that step 1 or step 2 reads some shape by.
    blocked: HashSet<(Arc<str>, u32)>,
    /// The first place of an instance the change leaves alone, by its stem and `ID`.
    pub(super) first: HashMap<(Arc<str>, u32), u32>,
    /// The stem of each master looked at.
    stems: HashMap<u32, Option<Arc<str>>>,
}

impl<'d> InstanceScan<'d> {
    pub(super) fn new(doc: &'d Document, named: &Changed, instances: &[Instance]) -> Self {
        let wanted: HashSet<(Arc<str>, u32)> = instances.iter().map(|(_, stem, was, _)| (Arc::clone(stem), *was)).collect();
        let wholes: HashMap<Arc<str>, (Arc<str>, u32)> =
            wanted.iter().map(|(stem, was)| (Arc::from(format!("{stem}.{was}")), (Arc::clone(stem), *was))).collect();
        let moved = named.iter().map(|c| c.0).chain(instances.iter().map(|i| i.0)).collect();
        let mut scan = InstanceScan { doc, wanted, wholes, moved, blocked: HashSet::new(), first: HashMap::new(), stems: HashMap::new() };
        // A changed shape that has a name was read by its old name and `ID`.
        for (_, old, _, was, _) in named {
            scan.block(old, *was);
        }
        scan
    }

    /// Notes that a shape named `name` with `id` is read by step 1 or step 2 of the pair it makes.
    fn block(&mut self, name: &Arc<str>, id: u32) {
        if let Some(pair) = self.wholes.get(name) {
            self.blocked.insert(pair.clone());
        }
        if self.wanted.contains(&(Arc::clone(name), id)) {
            self.blocked.insert((Arc::clone(name), id));
        }
    }

    /// Looks at the shape at `place` of the level.
    pub(super) fn note(&mut self, place: u32, shape: &Shape) {
        if self.moved.contains(&place) {
            return;
        }
        if let Some(name) = shape.name_u.as_ref().or(shape.name.as_ref()) {
            self.block(name, shape.id);
            return;
        }
        let Some(master) = shape.master else { return };
        let doc = self.doc;
        let stem = self.stems.entry(master).or_insert_with(|| doc.master(master).and_then(|m| diacraft_calc::master_stem(m))).clone();
        if let Some(stem) = stem.filter(|stem| self.wanted.contains(&(Arc::clone(stem), shape.id))) {
            self.first.entry((stem, shape.id)).or_insert(place);
        }
    }

    /// Gives `level` the changed instances that `<stem>.<ID>` reads, the first of a pair where there are several.
    pub(super) fn finish(self, mut instances: Vec<Instance>, level: &mut Level) {
        instances.shared_sort_by_key(|i| i.0);
        for (place, stem, was, id) in instances {
            let key = (stem, was);
            if !self.blocked.contains(&key) && self.first.get(&key).is_none_or(|first| *first > place) {
                level.add_instance(key.0, key.1, id);
            }
        }
    }
}
