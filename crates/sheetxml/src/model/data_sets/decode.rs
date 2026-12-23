//! The fields, children and building of a `data-set` element, as it is read.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::data_sets::{DataSet, Key, LinkReplace, MAX_DATA_COLUMNS, MAX_DATA_ROWS, MAX_LINK_RULES, ReadOnly};
use diacraft_doc::{Passthrough, RawAttrs};

use super::super::CodecError;
use super::super::decode::{Dec, Ours, limit};
use super::super::escape::base64_decode;
use super::super::kept::Rest;
use super::super::vocab::{at, el};
use super::{MAX_LINKS_PER_SET, SetRead, refusal, shared_texts, unpack_cells};
use crate::sheet::ns::Scope;

impl Dec<'_> {
    /// The fields of a `data-set` element, and the attributes it did not know.
    pub(super) fn data_set_fields(
        &mut self,
        e: &El,
        sc: &Scope<Ours>,
        read: &mut SetRead,
    ) -> Result<(Option<u32>, Option<String>, RawAttrs), CodecError> {
        let (mut id, mut key) = (None, None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::ID => id = Some(d.u32(&v)?),
                at::NAME => read.parts.name = Arc::from(&*v),
                at::NEXT_ROW => read.parts.next_row_id = d.u32(&v)?,
                at::KEY => key = Some(v.into_owned()),
                at::INTERVAL => read.parts.settings.interval = d.u32(&v)?,
                at::OVERWRITE => read.parts.settings.overwrite = d.flag(&v)?,
                at::NO_CONFLICT_WINDOW => read.parts.settings.no_conflict_window = d.flag(&v)?,
                at::REPLACE_LINKS => {
                    read.parts.settings.replace_links = LinkReplace::from_word(&v).ok_or_else(|| d.bad("a link replace rule that is none"))?;
                }
                at::OPTIONS => read.parts.settings.options = d.u32(&v)?,
                at::REFRESHED => read.parts.settings.time_refreshed = Some(Arc::from(&*v)),
                at::READ_ONLY => {
                    read.parts.read_only = Some(ReadOnly::from_word(&v).ok_or_else(|| d.bad("a reason for a read-only data set that is none"))?)
                }
                at::FROM_FILE => read.from_file = d.flag(&v)?,
                at::COMMAND => read.record.command = Some(Arc::from(&*v)),
                at::PART => read.record.part = Some(Arc::from(&*v)),
                at::REL_ID => read.record.rel_id = Some(Arc::from(&*v)),
                at::ROWSET => {
                    d.budget.charge_bytes(u64::try_from(v.len()).unwrap_or(u64::MAX))?;
                    let bytes = base64_decode(&v).ok_or_else(|| d.bad("rows that are not base64"))?;
                    read.record.rowset = Some(Arc::from(bytes));
                }
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let attrs = self.native_attrs(sc)?;
        Ok((id, key, attrs))
    }

    /// The children of a `data-set` element, with what it kept of its unknown attributes and nodes.
    pub(super) fn data_set_children(&mut self, e: &El, sc: &Scope<Ours>, id: u32, read: &mut SetRead, attrs: RawAttrs) -> Result<Rest, CodecError> {
        let mut rest = Rest::default();
        let mut nodes = Passthrough::new();
        self.children(e, sc, Some(&mut nodes), |d, child, local, csc| {
            match local {
                el::DATA_SOURCE if read.parts.source.is_none() => read.parts.source = Some(d.data_source(child, csc)?),
                el::DATA_CONNECTION if read.record.connection.is_none() => read.record.connection = Some(Arc::new(d.data_connection(child, csc)?)),
                el::DATA_COLUMNS => d.data_columns(child, csc, read)?,
                el::DATA_ROW => {
                    if read.parts.rows.len() >= MAX_DATA_ROWS {
                        return Err(limit("rows of a data set", MAX_DATA_ROWS));
                    }
                    read.parts.rows.push(d.data_row(child, csc)?);
                }
                el::DATA_LINK => {
                    if read.parts.links.len() >= MAX_LINKS_PER_SET {
                        return Err(limit("links of a data set", MAX_LINKS_PER_SET));
                    }
                    read.parts.links.push(d.data_link(child, csc)?);
                }
                el::DATA_CONFLICT => {
                    if read.parts.conflicts.len() >= MAX_LINKS_PER_SET {
                        return Err(limit("conflicts of a data set", MAX_LINKS_PER_SET));
                    }
                    read.parts.conflicts.push(d.data_conflict(child, csc)?);
                }
                el::DATA_RULE => {
                    if read.rules.len() >= MAX_LINK_RULES {
                        return Err(limit("Link Data rules of a data set", MAX_LINK_RULES));
                    }
                    read.rules.push(d.data_rule(child, csc)?);
                }
                el::DATA_MARKUP => {
                    if read.record.records.len() >= MAX_LINKS_PER_SET {
                        return Err(limit("markup of the records of a data set", MAX_LINKS_PER_SET));
                    }
                    read.record.records.push(d.data_markup(child, csc)?);
                }
                el::ATTR | el::KEPT => return d.rest_child(&mut rest, child, csc),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.finish_record(attrs, nodes, "data-set", &id.to_string());
        Ok(rest)
    }

    /// The data set that its fields, children and kept record make.
    pub(super) fn data_set_built(&mut self, read: SetRead, id: u32, key: Option<String>, rest: Rest) -> Result<DataSet, CodecError> {
        let SetRead { mut parts, mut record, from_file, columns, rules } = read;
        parts.id = id;
        parts.columns = columns;
        parts.key = match key {
            Some(text) => {
                let named = unpack_cells(&text, MAX_DATA_COLUMNS).ok_or_else(|| self.bad("a key that is not a list of columns"))?;
                Key::Columns(shared_texts(&named))
            }
            None => Key::RowOrder,
        };
        if from_file {
            record.attrs = rest.raw;
            record.kept = rest.kept;
            parts.file = Some(record);
        }
        let mut set = DataSet::new(parts).map_err(|why| refusal(self, &why))?;
        set.set_link_rules(rules).map_err(|why| refusal(self, &why))?;
        Ok(set)
    }
}
