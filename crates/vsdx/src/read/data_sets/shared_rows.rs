//! The rows of a part that several data sets name: parsed once, and their bytes held once, however many data sets name it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::data_sets::MAX_DATA_SETS;
use diacraft_opc::Rels;
use diacraft_opc::xml::El;

use super::Held;
use crate::ns::{Scope, ScopeExt};
use crate::parts::data_parts::{Rowset, RowsetRow, read_rowset};
use crate::read::reader::Reader;

/// What the read keeps of the parts of rows while it reads the list.
#[derive(Default)]
pub(super) struct SharedRows {
    /// How many data sets name each part.
    uses: HashMap<String, usize>,
    /// The rows of a part that more than one data set names, once parsed; `None` for a part that does not read.
    parsed: HashMap<String, Option<Arc<Rowset>>>,
    /// The bytes of a part, kept for the read-only data sets that name it.
    bytes: HashMap<String, Arc<[u8]>>,
    /// What the parsed rows were charged, to be given back when the list is read.
    charged: u64,
}

impl SharedRows {
    /// Counts the data sets of the list `root` (entered as `sc`) that name each part, by their `Rel`.
    pub(super) fn of(root: &El, sc: &Scope, rels: &Rels) -> SharedRows {
        let mut uses: HashMap<String, usize> = HashMap::new();
        // No more sets than the read takes: each one is looked up among the relationships.
        for set in root.elements().filter(|e| e.local() == "DataRecordSet").take(MAX_DATA_SETS) {
            let csc = sc.enter(set);
            let id = set.elements().find_map(|e| {
                let esc = csc.enter(e);
                (e.local() == "Rel" && esc.ns_of(e).is_ours()).then(|| esc.rel_id(e)).flatten()
            });
            let part = id.and_then(|id| rels.items.iter().find(|r| r.id == id)).and_then(|r| r.target.clone());
            if let Some(part) = part {
                *uses.entry(part).or_default() += 1;
            }
        }
        SharedRows { uses, ..SharedRows::default() }
    }

    /// What the parsed rows were charged.
    pub(super) fn charged(&self) -> u64 {
        self.charged
    }
}

impl Reader<'_> {
    /// The rowset of the part `part`, parsed once when more than one data set names it; `None` for a part that does not read as a rowset.
    pub(super) fn rowset_of_part(&mut self, part: &str, shared: &mut SharedRows) -> Result<Option<Arc<Rowset>>, Held> {
        let named_twice = shared.uses.get(part).is_some_and(|n| *n > 1);
        if let Some(parsed) = shared.parsed.get(part) {
            return Ok(parsed.clone());
        }
        let Some((root, held)) = self.data_tree(part)? else {
            if named_twice {
                shared.parsed.insert(part.to_owned(), None);
            }
            return Ok(None);
        };
        let rowset = read_rowset(&root).map(Arc::new);
        if !named_twice {
            self.give_bytes(held);
            return Ok(rowset);
        }
        // The rows stay for the other data sets, and are paid for while the tree still is.
        let size = rowset.as_deref().map_or(0, rowset_size);
        let paid = self.pay(size);
        self.give_bytes(held);
        paid?;
        shared.charged = shared.charged.saturating_add(size);
        shared.parsed.insert(part.to_owned(), rowset.clone());
        Ok(rowset)
    }

    /// The bytes of the part `part`, for a read-only data set whose rows a save writes as they were: one copy for all that name it.
    pub(super) fn shared_bytes(&mut self, part: &str, shared: &mut SharedRows) -> Result<Option<Arc<[u8]>>, Held> {
        if let Some(bytes) = shared.bytes.get(part) {
            return Ok(Some(Arc::clone(bytes)));
        }
        let Some(bytes) = self.bytes_of(part) else { return Ok(None) };
        self.pay(bytes.len() as u64)?;
        let bytes: Arc<[u8]> = Arc::from(bytes);
        shared.bytes.insert(part.to_owned(), Arc::clone(&bytes));
        Ok(Some(bytes))
    }
}

/// The bytes a parsed rowset takes, about: a place for each heading, row and value, and their texts. Short values take several times what the part wrote them in.
fn rowset_size(rowset: &Rowset) -> u64 {
    let headings = rowset.headings.iter().fold(0_usize, |n, h| n.saturating_add(size_of::<String>()).saturating_add(h.len()));
    let all = rowset.rows.iter().fold(headings, |n, row| {
        let row_and_values = n.saturating_add(size_of::<RowsetRow>());
        row.values.iter().fold(row_and_values, |n, (_, value)| n.saturating_add(size_of::<(usize, String)>()).saturating_add(value.len()))
    });
    all as u64
}
