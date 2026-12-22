//! The phases of reading DiaCraft's solution part: its tree from the solutions index, and the charge for the tree and the copy the document keeps.

use diacraft_opc::Rel;
use diacraft_opc::xml::El;
use diacraft_sheetxml::price::{self, kept_bytes};

use crate::ns::{Scope, ScopeExt};
use crate::passthrough::element_cost;
use crate::read::reader::Reader;
use crate::report::DiacraftPart;

impl Reader<'_> {
    /// The part named by the `DiaCraft` row of the solutions index `root`, parsed: the row, its relationship, the part, its size cap and its XML parse.
    pub(super) fn solution_tree<'a>(&mut self, index: &str, root: &'a El) -> Result<(String, El, &'a El, usize), DiacraftPart> {
        let sc = Scope::empty().enter(root);
        let Some(row) = root.elements().find(|e| sc.enter(e).is(e, "Solution") && e.attr("Name") == Some("DiaCraft")) else {
            return Err(DiacraftPart::Absent);
        };
        let rsc = sc.enter(row);
        let Some(rel_id) = row.elements().find_map(|e| rsc.enter(e).rel_id(e)) else {
            return Err(DiacraftPart::Unreadable("solution row has no Rel"));
        };
        let Ok(rels) = self.rels_of(index) else { return Err(DiacraftPart::Unreadable("solutions relationships not readable")) };
        let target: Option<&Rel> = rels.get(rel_id);
        let Some(part) = target.and_then(|r| r.target.clone()) else {
            return Err(DiacraftPart::Unreadable("solution relationship leads nowhere"));
        };
        let rel_count = rels.items.len();
        let Some(bytes) = self.bytes_of(&part) else { return Err(DiacraftPart::Unreadable("solution part missing")) };
        if bytes.len() as u64 > self.limits.max_solution_part_bytes {
            self.notes.warn("diacraft_not_kept", || {
                "the DiaCraft part of the file is larger than DiaCraft reads, so DiaCraft's own settings are not read and are left as they are"
                    .to_owned()
            });
            return Err(DiacraftPart::Unreadable("solution part too large"));
        }
        let Ok(xml) = self.xml_limits(bytes) else { return Err(DiacraftPart::Unreadable("solution part not read: the memory is spent")) };
        let Ok(solution) = crate::work::parse(bytes, &xml) else { return Err(DiacraftPart::Unreadable("solution part not XML")) };
        Ok((part, solution, row, rel_count))
    }

    /// The `dc:version` of the solution's `Data` and how many elements the `Data` holds. → the version, or the state when the data states none.
    pub(super) fn solution_version(&mut self, data: &El, dsc: &Scope) -> Result<(String, usize), DiacraftPart> {
        let version = data
            .attrs
            .iter()
            .find(|(k, _)| dsc.is_attr_in(k, "version", diacraft_doc::DIACRAFT_URN))
            .map(|(_, v)| v.chars().take(32).collect::<String>());
        let Some(version) = version else {
            self.notes.warn("diacraft_not_kept", || {
                "the DiaCraft data of the file states no version, so DiaCraft's own settings are not read and are left as they are".to_owned()
            });
            return Err(DiacraftPart::Unreadable("no version"));
        };
        Ok((version, data.elements().count()))
    }

    /// Charges the tree of the solution part and the copy the document keeps, less what the known items already take, to the read's pool. → the tree's bytes held, or `None`
    /// when the document cannot keep it (and the warning is said).
    pub(super) fn charge_solution(&mut self, solution: &El, data: &El, known: &[(usize, crate::carry::Item<'_>)]) -> Option<u64> {
        let (mut item_bytes, mut item_items) = (0u64, 0usize);
        for (_, item) in known {
            item_bytes = item_bytes.saturating_add(kept_bytes(item.wrapper));
            item_items = item_items.saturating_add(element_cost(item.wrapper));
        }
        let tree = crate::read::unheld::tree_bytes(solution);
        let copy = kept_bytes(data).saturating_sub(item_bytes).saturating_add(price::SEEN_ENTRY_BYTES);
        let tree_held = self.take_exact(tree).is_ok();
        let copy_held = tree_held && self.take_bytes(copy).is_ok();
        if !(copy_held && self.take_items(element_cost(data).saturating_sub(item_items)).is_ok()) {
            if copy_held {
                self.give_bytes(price::with_margin(copy));
            }
            if tree_held {
                self.give_bytes(tree);
            }
            self.notes.warn("diacraft_not_kept", || {
                "the DiaCraft data of the file has more items than the document can keep, so DiaCraft's own settings are not read".to_owned()
            });
            return None;
        }
        Some(tree)
    }
}
