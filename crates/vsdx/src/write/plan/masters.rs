//! The phases of the masters' save: the parts of the masters that changed, then the masters index.

use std::collections::HashMap;

use diacraft_doc::Master;
use diacraft_opc::name::fold;

use crate::ns::{Scope, VIS, rel_type};
use crate::write::foreign::page_rows::Carried;
use crate::write::trees::build::{self, master_attrs};
use crate::write::trees::par::Rewrite;
use crate::write::trees::parts::{Tree, folder_of, relative_target};
use crate::write::trees::patch;
use crate::write::{NameWalk, Plan, R, WriteError};

use super::matched::{Matched, Step};
use super::shared_parts::SharedMasters;
use super::{CT_MASTER, CT_MASTERS, new_content};

impl Plan<'_> {
    /// Patches the parts of the masters that stay and notes those taken out: whether the masters index differs.
    pub(super) fn master_jobs(&mut self, masters: &Matched<'_, Master>) -> R<bool> {
        let mut shared = self.shared_masters(masters);
        let (index_changed, gone) = masters.patch(self, master_row_same, |plan, i, _, old, new| plan.master_step(i, old, new, &mut shared))?;
        self.removed_masters.extend(gone);
        Ok(index_changed)
    }

    /// What the walk asks of the master at `i` of the baseline: its part patched when its shapes or connects changed, and the index rewritten when it has no part and needs none.
    /// A master whose part another row keeps is patched in a part of its own.
    fn master_step<'r>(&mut self, i: usize, old: &'r Master, new: &'r Master, shared: &mut SharedMasters) -> R<Step<'r>> {
        if old.shapes == new.shapes && old.connects == new.connects {
            return Ok(Step::Same);
        }
        // (A part patched is an edit when its patch changes its bytes: `rewrite_all`. A master that has no part of its own is one through its index.)
        match self.base_master_parts.get(i).cloned().flatten() {
            Some(part) => {
                let part = self.part_of_its_own(i, old, part, shared)?;
                let rels_made = self.restore_picture_rows(&part, &old.shapes, &new.shapes)?;
                Ok(Step::Patch(Rewrite {
                    part,
                    root: "MasterContents",
                    shapes: (&old.shapes, &new.shapes),
                    connects: (&old.connects, &new.connects),
                    rels_made,
                }))
            }
            None if old.rel_id.is_none() => Ok(Step::Index),
            None => Err(WriteError::Unsupported("an edit to a master whose part is not in the file")),
        }
    }

    /// The masters index: rows added, taken out and changed, and the parts of the masters added.
    pub(super) fn masters_index_edit(&mut self, masters: &Matched<'_, Master>) -> R<()> {
        let index = match self.masters_index.clone() {
            Some(index) => index,
            None if masters.now.is_empty() => return Ok(()),
            None => self.create_index("masters", "masters", "Masters", CT_MASTERS)?,
        };
        self.rels_mut(&index)?;
        // **The rows of the masters that get a part of their own**: a row for every picture their shapes name, found before any master is taken out, as for the pages
        // (`page_rows.rs`). They are the masters the file has no row for, and those whose row names no part (`patch::patch_masters`).
        let new_parts: Vec<&Master> = masters
            .now
            .iter()
            .enumerate()
            .filter(|(j, _)| masters.places.get(*j).copied().flatten().and_then(|i| masters.base.get(i)).is_none_or(|old| old.rel_id.is_none()))
            .map(|(_, m)| *m)
            .collect();
        let carried = self.carry_new_masters(&new_parts)?;
        // The masters taken out go in one pass: their relationships, their parts, their types and what only they reached.
        let gone: Vec<(Option<String>, Option<String>)> = masters
            .used
            .iter()
            .enumerate()
            .filter(|(_, was_used)| !**was_used)
            .filter_map(|(i, _)| {
                masters.base.get(i).map(|old| (old.rel_id.as_deref().map(str::to_owned), self.base_master_parts.get(i).cloned().flatten()))
            })
            .collect();
        let staying =
            masters.base.iter().zip(&masters.used).filter(|(_, was_used)| **was_used).filter_map(|(old, _)| old.rel_id.as_deref()).collect();
        self.remove_items(&index, &gone, &staying)?;
        let (mut tree, _room) = build::open_tree(&index, self.bytes_of(&index), "Masters", "the masters part is not in the file")?;
        let sc = Scope::empty().enter(&tree.root);
        let pending = self.number_new_masters(&index, &mut tree, &sc, masters)?;
        let out = tree.bytes(&index)?;
        self.set_part(&index, out, None);
        self.write_new_masters(pending, &carried)
    }

    /// Patches the rows of the masters index `tree` to the model's, with a part name and a relationship id for each master that gets a part: the `ID` and part of each, in the order given.
    fn number_new_masters(&mut self, index: &str, tree: &mut Tree, sc: &Scope, masters: &Matched<'_, Master>) -> R<Vec<(u32, String)>> {
        let mut pending: Vec<(u32, String)> = Vec::new();
        // The names and the ids are found by walks that go up the numbers once across all the masters made: a master at a time would try the names
        // from the first and collect the ids in use again for each, which is the square of the masters.
        let mut names = NameWalk::new(folder_of(index), "master", ".xml");
        let mut ids = self.rels_mut(index)?.id_walk();
        let mut out_of_numbers = false;
        {
            let mut alloc = |m: &Master, is_new: bool| -> Option<String> {
                if !is_new && m.shapes.is_empty() && m.connects.is_empty() {
                    return None;
                }
                let (Some(part), Some(id)) = (self.next_name(&mut names), ids.next()) else {
                    out_of_numbers = true;
                    return None;
                };
                self.reserved.insert(fold(&part));
                let rels = self.rels.get_mut(&fold(index))?;
                rels.add(&id, &rel_type(VIS, "master"), &relative_target(index, &part));
                self.master_part.insert(m.id, part.clone());
                pending.push((m.id, part));
                Some(id)
            };
            patch::patch_masters(&mut tree.root, sc, &masters.base, &masters.now, &mut alloc)?;
        }
        if out_of_numbers {
            return Err(WriteError::Limit("no part name or relationship id was left for a master"));
        }
        Ok(pending)
    }

    /// Writes the part of each master of `pending`, from the model, with the rows its shapes name.
    fn write_new_masters(&mut self, pending: Vec<(u32, String)>, carried: &HashMap<u32, Carried>) -> R<()> {
        let doc = self.doc;
        for (id, part) in pending {
            let Some(m) = doc.master(id) else { continue };
            let made = carried.get(&id);
            let shapes = made.and_then(|c| c.shapes.as_ref()).unwrap_or(&m.shapes);
            let content = new_content("MasterContents", shapes, &m.connects, &m.ext)?;
            self.set_part(&part, content.bytes(&part)?, Some(CT_MASTER));
            if let Some(made) = made {
                self.write_carried(&part, made)?;
            }
        }
        Ok(())
    }
}

/// Whether two masters are the same row of the masters index: everything but their shapes and the writer's `r:id`.
fn master_row_same(a: &Master, b: &Master) -> bool {
    std::ptr::eq(a, b) || (master_attrs(a) == master_attrs(b) && a.sheet == b.sheet && a.passthrough == b.passthrough && a.icon == b.icon)
}
