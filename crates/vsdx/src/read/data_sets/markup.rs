//! What a file holds on a record of its data list that DiaCraft has no field for, as the read keeps it with the record.

use std::sync::Arc;

use diacraft_doc::data_sets::{DataRecord, DataSet, RecordMarkup};
use diacraft_doc::{Passthrough, RawAttrs};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::passthrough::{element_bytes, element_cost, is_blank, keep, raw_node};

use super::{Held, KEPT_ITEM_BYTES, MAX_KEPT_ELEMENTS, declaration, keep_attr};
use crate::ns::{Scope, ScopeExt};
use crate::read::reader::Reader;

/// The attributes and nodes a record holds beside the fields the model has, and the numbers of it that are no numbers.
#[derive(Default)]
pub(super) struct Extras {
    pub attrs: RawAttrs,
    pub kept: Passthrough,
    pub unread: Vec<(Arc<str>, u32)>,
}

impl Extras {
    fn is_empty(&self) -> bool {
        self.attrs.is_empty() && self.kept.is_empty()
    }

    /// The markup of the record `record`, when there is any.
    pub fn of(self, record: DataRecord) -> Option<RecordMarkup> {
        (!self.is_empty()).then_some(RecordMarkup { record, attrs: self.attrs, kept: self.kept, unread: self.unread })
    }

    /// Keeps the text of the number `name` that is none, which the model shows as `shown`.
    pub(crate) fn number_is_none(&mut self, name: &str, text: &str, shown: u32) {
        self.attrs.push(name, text);
        self.unread.push((Arc::from(name), shown));
    }
}

impl Reader<'_> {
    /// What `e`, entered as `sc`, holds beside the attributes `fields` names, a relationship id and a declaration of the list's own namespaces, and beside the children `typed` says the model has.
    pub(super) fn extras(&mut self, e: &El, sc: &Scope, fields: &[&str], typed: impl Fn(&El) -> bool) -> Result<Extras, Held> {
        let mut out = Extras::default();
        for (name, value) in &e.attrs {
            if fields.contains(&name.as_str()) || declaration(name, value) || sc.is_rel_id_attr(name) {
                continue;
            }
            self.pay((name.len() as u64).saturating_add(value.len() as u64).saturating_add(64))?;
            keep_attr(&mut out.attrs, name, value)?;
        }
        let mut place = 0_usize;
        for node in &e.children {
            match node {
                Node::El(child) if typed(child) => place = place.saturating_add(1),
                other => self.keep_node(&mut out.kept, place, other)?,
            }
        }
        Ok(out)
    }

    /// Keeps a node that stood after `place` of the model's children; blank text between elements is layout and is not kept.
    pub(super) fn keep_node(&mut self, kept: &mut Passthrough, place: usize, node: &Node) -> Result<(), Held> {
        let bytes = match node {
            Node::El(child) => (element_cost(child) as u64).saturating_mul(KEPT_ITEM_BYTES).saturating_add(element_bytes(child) as u64),
            Node::Text(t) | Node::CData(t) if is_blank(t) => return Ok(()),
            Node::Text(t) | Node::CData(t) | Node::Comment(t) => KEPT_ITEM_BYTES.saturating_add(t.len() as u64),
            Node::Pi { target, data } => KEPT_ITEM_BYTES.saturating_add(target.len() as u64).saturating_add(data.len() as u64),
        };
        if kept.len() >= MAX_KEPT_ELEMENTS {
            return Err(Held::because("more elements the model has no field for than it keeps"));
        }
        self.pay(bytes)?;
        keep(kept, place, raw_node(node));
        Ok(())
    }
}

/// Keeps the text of a `NextRowID` that is no number on `set`, whose rows give the number the model takes in its place.
pub(super) fn keep_next_row_text(set: &mut DataSet, text: &str) {
    let mut markup = Extras::default();
    markup.number_is_none("NextRowID", text, set.next_row_id());
    let mut record = set.file_record().cloned().unwrap_or_default();
    record.records.extend(markup.of(DataRecord::Set));
    set.set_file_record(Some(record));
}
