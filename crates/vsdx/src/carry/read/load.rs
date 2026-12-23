//! The blobs an item names: the macro parts a file that allows none leaves out, and one record's load.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::is_macro_name;
use diacraft_opc::xml::El;
use diacraft_sheetxml::model::{BlobRecord, stamp_of_bytes};
use diacraft_sheetxml::price::arc_str;

use super::Parts;
use crate::read::reader::Reader;

/// What loading one blob record gave.
pub(super) enum BlobLoad {
    Loaded(Arc<[u8]>),
    Missing,
    Twice,
    Unaffordable,
    MacroSkipped,
}

impl Reader<'_> {
    /// The bytes one blob record names, copied into the model once for each part: the record's relationship, the part's size, its stamp and the pool's charge.
    pub(super) fn load_one(&mut self, record: &BlobRecord, skip: &HashSet<u32>, named: &HashMap<&str, u32>, parts: &mut Parts<'_>) -> BlobLoad {
        crate::work::carry_part_read(1);
        self.notes.report.carry.parts_seen = self.notes.report.carry.parts_seen.saturating_add(1);
        if skip.contains(&record.id.0) {
            return BlobLoad::MacroSkipped;
        }
        if named.get(record.path.as_str()).copied().unwrap_or(0) > 1 {
            return BlobLoad::Twice;
        }
        let Some(row) = parts.by_id.get(record.path.as_str()) else {
            return BlobLoad::Missing;
        };
        let Some(bytes) = row.target.as_deref().and_then(|target| self.bytes_of(target)) else {
            return BlobLoad::Missing;
        };
        // What the record says it is: the size first, which costs nothing; the stamp of the bytes is the codec's to check as it takes them.
        if u64::try_from(bytes.len()).ok() != Some(record.size) {
            return BlobLoad::Missing;
        }
        let copy = match parts.copies.get(&record.path) {
            Some(copy) => copy.clone(),
            None => {
                // Charged first, as every byte the model keeps is.
                let made = if self.take_exact(arc_str(bytes.len())).is_ok() {
                    crate::work::carry_blob_bytes(bytes.len());
                    Some(Arc::<[u8]>::from(bytes))
                } else {
                    None
                };
                parts.copies.insert(record.path.clone(), made.clone());
                if made.is_none() {
                    return BlobLoad::Unaffordable;
                }
                made
            }
        };
        if let Some(copy) = copy
            && stamp_of_bytes(&copy) == record.stamp
        {
            BlobLoad::Loaded(copy)
        } else {
            BlobLoad::Missing
        }
    }

    /// The four warnings of a blob list's losses.
    pub(super) fn warn_blob_losses(&mut self, missing: u64, twice: u64, unaffordable: u64, macro_skipped: u64) {
        if macro_skipped > 0 {
            self.notes.warn("diacraft_macro_refused", || {
                format!("{macro_skipped} parts of a macro project that DiaCraft's part carries are left out: the type of the file allows no macros")
            });
        }
        if missing > 0 {
            self.notes.warn("diacraft_part_missing", || {
                format!("{missing} parts that DiaCraft's part names are not in the file, or are not what the item says, and are left out")
            });
        }
        if twice > 0 {
            self.notes.warn("diacraft_part_twice", || {
                format!("{twice} parts that DiaCraft's part carries are named by more than one record of one item, and are left out")
            });
        }
        if unaffordable > 0 {
            self.notes.warn("diacraft_items_not_read", || {
                format!("{unaffordable} parts that DiaCraft's part carries are left out: the memory a read may hold is spent")
            });
        }
    }
}

/// The blob numbers of macro parts that no other part names, when the file's type allows no macros.
pub(super) fn macro_blobs(fragment: &El, macros: bool) -> HashSet<u32> {
    if macros {
        return HashSet::new();
    }
    let (mut of_macros, mut of_others): (HashSet<u32>, HashSet<u32>) = (HashSet::new(), HashSet::new());
    for part in fragment.children_named("part") {
        let Some(blob) = part.attr("blob").and_then(|v| v.parse::<u32>().ok()) else { continue };
        let name = crate::carry::get_text(part, "name").unwrap_or_default();
        let by_role = matches!(part.attr("role"), Some("macro-project" | "macro-signature" | "macro-data"));
        let macro_part = part.attr("format") != Some("vsdx") && (by_role || is_macro_name(&name));
        if macro_part {
            of_macros.insert(blob);
        } else {
            of_others.insert(blob);
        }
    }
    of_macros.difference(&of_others).copied().collect()
}
