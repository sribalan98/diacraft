//! What the model has no field for in an element the reader types, held in the `vsdx` side of the owner's extension slot.
//!
//! An element the reader reads into a typed place with no field for the rest (`Colors`, `ColorEntry`, `Rel`, `Shapes`, `Text`, `Connects`, a part's root,
//! ...) may also hold a foreign attribute, a namespace declaration, a comment or a child. So that a read drops none of them, each is held as a [`Kept`]
//! under the element's local name (`docs/diacraft-format.md` 3.12 and 3.13), each node after as many of the element's typed children as came before it.
//! [`Reader::put_rest`] says which object holds which element's entry, and [`Reader::put_mark`] the entries that say how the file spelt what the model holds
//! as a field. The standard declarations of a part's root are not held ([`is_standard_declaration`]), and blank text between elements is layout, as
//! everywhere (`passthrough.rs`). Every attribute, node and slot is charged to the read's pool before it is made (`cost.rs`); a file past the pool is
//! refused in words.

mod kept_order;
mod tree_figures;
mod xml_metrics;

pub(crate) use kept_order::KeptOrder;
pub(crate) use tree_figures::TreeFigures;
pub(crate) use xml_metrics::XmlMetrics;

use std::sync::Arc;

use diacraft_doc::{Ext, Kept};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::price;

use crate::error::VsdxError;
use crate::ns::{NS_REL, Scope, ScopeExt};
use crate::read::cost;
use crate::read::reader::Reader;

impl Reader<'_> {
    /// Holds the attributes of `el` that `held` does not name, the declarations among them, in `kept.raw`. **The items of the attributes are the caller's**
    /// (it took them with the element's own); `items` says to take them here, for an element whose items nothing took (a part's root).
    pub(crate) fn hold_attrs(&mut self, el: &El, kept: &mut Kept, held: impl Fn(&str) -> bool, items: bool) -> Result<(), VsdxError> {
        for (name, value) in &el.attrs {
            if held(name) {
                continue;
            }
            if items {
                self.take_items(1)?;
            }
            self.take_bytes(price::raw_attr_bytes(kept.raw.len(), name.len(), value.len()))?;
            kept.raw.push(name, value);
        }
        Ok(())
    }

    /// Holds what the root of a part has that no field of the model has: its attributes but the standard declarations. Its children are the caller's, which
    /// knows which it models and where each of the others goes.
    pub(crate) fn hold_root(&mut self, root: &El) -> Result<Kept, VsdxError> {
        let mut kept = Kept::default();
        for (name, value) in &root.attrs {
            if is_standard_declaration(name, value) {
                continue;
            }
            self.take_items(1)?;
            self.take_bytes(price::raw_attr_bytes(kept.raw.len(), name.len(), value.len()))?;
            kept.raw.push(name, value);
        }
        Ok(kept)
    }

    /// Holds every child of `el` that is not a blank run of text, after no typed child: for an element whose children the model does not read at all.
    pub(crate) fn hold_children(&mut self, el: &El, kept: &mut Kept) -> Result<(), VsdxError> {
        for node in &el.children {
            match node {
                Node::El(child) => self.pass_element(&mut kept.kept, 0, child)?,
                other => self.pass_other(&mut kept.kept, 0, other)?,
            }
        }
        Ok(())
    }

    /// The `Rel` of a page, a master or a `ForeignData`: its relationship id is held (in the field that says it); its other attributes, its declarations and
    /// its children are held here.
    pub(crate) fn hold_rel(&mut self, rel: &El, sc: &Scope) -> Result<Kept, VsdxError> {
        let mut kept = Kept::default();
        self.hold_attrs(rel, &mut kept, |name| sc.is_rel_id_attr(name), false)?;
        self.hold_children(rel, &mut kept)?;
        Ok(kept)
    }

    /// Puts `kept` in the `vsdx` side of `slot` under `key` **whether or not it holds anything**: an entry that says a thing was so (a `PageSheet` that was not there, a text that came before a `Rel`).
    ///
    /// These entries say how the file spelt what the model holds as a field and not as a spelling, so that a save gives the same content: `NoPageSheet` on a row of the
    /// pages index or the masters index that had no `PageSheet`, `NoFaceNames` on the document whose part had no `FaceNames`, `NoName` on a row of the pages index that
    /// had no `Name` (the model's name is then the `NameU`, and a writer writes no `Name` while it still is), `TextFirst` on a `ForeignData` whose text came before its
    /// `Rel`, and `KeptOrder` ([`Reader::put_order`]). The entries of the property parts are in `VsdxHeld::props_rest` (`held.rs`).
    pub(crate) fn put_mark<T: Default + Clone + PartialEq>(&mut self, slot: &mut Ext<T>, key: &str, kept: Kept) -> Result<(), VsdxError> {
        let have = slot.get().map_or(0, |data| data.vsdx.0.len());
        let record = if slot.is_empty() { cost::ext_data_bytes::<T>() } else { 0 };
        self.take_bytes(cost::rest_entry_bytes(have, key.len()).saturating_add(record))?;
        slot.make_mut().vsdx.0.push((Arc::from(key), kept));
        Ok(())
    }

    /// Puts the order the kept nodes of an element and of its sheet came in (`KeptOrder`) in `slot`, when they interleave.
    pub(crate) fn put_order<T: Default + Clone + PartialEq>(&mut self, slot: &mut Ext<T>, order: KeptOrder) -> Result<(), VsdxError> {
        let Some(order) = order.interleaved() else { return Ok(()) };
        let mut kept = Kept::default();
        self.take_items(1)?;
        self.take_bytes(price::raw_attr_bytes(0, "order".len(), order.len()))?;
        kept.raw.push("order", &order);
        self.put_mark(slot, "KeptOrder", kept)
    }

    /// Puts `kept` in the `vsdx` side of `slot` under `key`, if it holds anything. The record of the slot is made at the first entry, and both are
    /// charged before they are made.
    ///
    /// Which object holds which element's entry, and under which key: the document holds those of the document part's root (`VisioDocument`), `Colors`,
    /// `ColorEntry/<IX>`, `FaceNames` and `StyleSheets`, and of the roots of the pages index and the masters index (`Pages`, `Masters`); a font holds its
    /// `FaceName`; a page or a master holds the `Rel` of its row, the root of its part (`PageContents` or `MasterContents`), its `Shapes` and its `Connects`;
    /// a group's shape holds its `Shapes`; a text holds its `Text` (the attributes: its parts are its comments and children); a `ForeignData` holds its `Rel`;
    /// a connect holds `Connect` (its attributes are its `raw`). A key comes up twice on one owner only for a colour entry whose `IX` is used twice, and the
    /// entries are then in the order of the file.
    pub(crate) fn put_rest<T: Default + Clone + PartialEq>(&mut self, slot: &mut Ext<T>, key: &str, kept: Kept) -> Result<(), VsdxError> {
        if kept.raw.is_empty() && kept.kept.is_empty() {
            return Ok(());
        }
        let have = slot.get().map_or(0, |data| data.vsdx.0.len());
        let record = if slot.is_empty() { cost::ext_data_bytes::<T>() } else { 0 };
        self.take_bytes(cost::rest_entry_bytes(have, key.len()).saturating_add(record))?;
        slot.make_mut().vsdx.0.push((Arc::from(key), kept));
        Ok(())
    }

    /// As [`Reader::put_rest`], into a list that is not in a slot yet (a part's, shared by every row that names the part).
    pub(crate) fn push_rest(&mut self, list: &mut Vec<(Arc<str>, Kept)>, key: &str, kept: Kept) -> Result<(), VsdxError> {
        if kept.raw.is_empty() && kept.kept.is_empty() {
            return Ok(());
        }
        self.take_bytes(cost::rest_entry_bytes(list.len(), key.len()))?;
        list.push((Arc::from(key), kept));
        Ok(())
    }

    /// Puts a part's list (`Parsed::ext`) into the slot of a page or master that names the part, charging the slot's record and the list, which is a copy of its
    /// own (the entries are shared).
    pub(crate) fn attach_rest<T: Default + Clone + PartialEq>(&mut self, slot: &mut Ext<T>, list: &[(Arc<str>, Kept)]) -> Result<(), VsdxError> {
        if list.is_empty() {
            return Ok(());
        }
        let keys = list.iter().fold(0u64, |sum, (key, _)| sum.saturating_add(price::arc_str(key.len())));
        let entries = price::heap(list.len().saturating_mul(std::mem::size_of::<(Arc<str>, Kept)>()));
        self.take_bytes(cost::ext_data_bytes::<T>().saturating_add(entries).saturating_add(keys))?;
        slot.make_mut().vsdx.0.extend(list.iter().cloned());
        Ok(())
    }
}

/// Whether a root's attribute is one of the standard declarations every writer regenerates: the default namespace of the vocabulary **of 2012** (the one a writer makes), and `r` for the
/// relationships namespace. **A part in the namespace of 2011 holds its declaration** (`xmlns` in the `raw` of its `vsdx` entry), so that a writer gives the part back in the namespace it was in.
pub(crate) fn is_standard_declaration(name: &str, value: &str) -> bool {
    if name == "xmlns" {
        return matches!(crate::ns::ns_of_uri(value), crate::ns::Ns::Main2012);
    }
    name.strip_prefix("xmlns:") == Some("r") && value == NS_REL
}

/// The bytes of memory a tree holds: each element's node and the allocations behind it (its name, its list of attributes and each name and value in it, its list
/// of children, and each text, comment and instruction among them), at the capacity each has and as the allocator hands them out. **The root is counted too.**
/// The container's parser makes a list of attributes with one place for each attribute its scan of the tag counts, and a list of children with room for four at its
/// first child that grows by an eighth when it is full and is cut to its length when its element ends with two places or more to spare: this is what the tree
/// holds and not what an average item costs. No recursion.
pub(crate) fn tree_bytes(root: &El) -> u64 {
    use diacraft_sheetxml::model::cost::chunk;
    // An allocation of a string or a list: nothing when it has no room at all.
    fn heap(capacity: usize, size: usize) -> u64 {
        if capacity == 0 { 0 } else { chunk(capacity.saturating_mul(size)) as u64 }
    }
    let mut total = std::mem::size_of::<El>() as u64;
    let mut stack: Vec<&El> = vec![root];
    while let Some(el) = stack.pop() {
        total = total.saturating_add(heap(el.name.capacity(), 1)).saturating_add(heap(el.attrs.capacity(), std::mem::size_of::<(String, String)>()));
        for (k, v) in &el.attrs {
            total = total.saturating_add(heap(k.capacity(), 1)).saturating_add(heap(v.capacity(), 1));
        }
        total = total.saturating_add(heap(el.children.capacity(), std::mem::size_of::<Node>()));
        for node in &el.children {
            let more = match node {
                Node::El(child) => {
                    stack.push(child);
                    0
                }
                Node::Text(t) | Node::CData(t) | Node::Comment(t) => heap(t.capacity(), 1),
                Node::Pi { target, data } => heap(target.capacity(), 1).saturating_add(heap(data.capacity(), 1)),
            };
            total = total.saturating_add(more);
        }
    }
    total
}

/// A part name for a message or a `detail`, when it is one the format or the package structure names (a part reached by a relationship from the
/// document, or by a fixed name), and its role when it might be anything a person typed: **a part name is package structure, not content, and
/// `detail` carries it only when it holds nothing but letters, digits and `/ . _ -` and is short**; any other name is called by its role.
pub fn part_label(role: &'static str, name: &str) -> Arc<str> {
    const MOST: usize = 80;
    let plain = !name.is_empty()
        && name.len() <= MOST
        && name.starts_with('/')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-'));
    if plain { Arc::from(name) } else { Arc::from(role) }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/read/unheld/tests.rs"]
mod tests;
