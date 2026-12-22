//! The `data-markup` element: what a file held on one record of a data set that no field of the model says, by the record's kind and what names it.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::data_sets::{DataRecord, LinkRule, LinkTarget, RecordMarkup};

use super::super::CodecError;
use super::super::decode::{Dec, Ours};
use super::super::encode::Encoder;
use super::super::kept::Rest;
use super::super::vocab::{at, el};
use super::pack_cells;
use crate::sheet::ns::Scope;

/// The most numbers that are no numbers one record holds.
const MAX_UNREAD: usize = 16;

/// What the attributes of a `data-markup` element say of its record, as read.
#[derive(Default)]
struct Named {
    word: Option<String>,
    column: Option<Arc<str>>,
    row: u32,
    page: u32,
    shape: u32,
    target: Option<String>,
    label: Arc<str>,
    unread: Option<String>,
}

impl Named {
    fn record(&self) -> Option<DataRecord> {
        let column = || self.column.clone();
        let (row, page, shape) = (self.row, self.page, self.shape);
        Some(match self.word.as_deref()? {
            "set" => DataRecord::Set,
            "rel" => DataRecord::Rel,
            "columns" => DataRecord::Columns,
            "column" => DataRecord::Column(column()?),
            "link" => DataRecord::Link { row, page, shape },
            "conflict" => DataRecord::Conflict { row, page, shape },
            "key" => DataRecord::Key(column()?),
            "key-value" => DataRecord::KeyValue { column: column()?, row },
            "rule" => {
                let target = match self.target.as_deref()? {
                    "text" => LinkTarget::Text,
                    "name" => LinkTarget::Name,
                    "field" => LinkTarget::Field(Arc::clone(&self.label)),
                    _ => return None,
                };
                DataRecord::Rule(LinkRule { column: column()?, target })
            }
            _ => return None,
        })
    }
}

impl Encoder<'_> {
    pub(super) fn data_markup_el(&mut self, markup: &RecordMarkup) -> Result<El, CodecError> {
        let mut e = self.elem(el::DATA_MARKUP);
        self.record_name(&mut e, &markup.record)?;
        if !markup.unread.is_empty() {
            let shown: Vec<String> = markup.unread.iter().map(|(_, value)| value.to_string()).collect();
            let cells = markup.unread.iter().zip(&shown).flat_map(|((name, _), value)| [Some(&**name), Some(value.as_str())]);
            let text = pack_cells(cells);
            self.put_str(&mut e, at::UNREAD, &text)?;
        }
        self.raw_attrs(&mut e, &markup.attrs)?;
        self.kept(&mut e, &markup.kept)?;
        Ok(e)
    }

    /// The record's kind and what names it.
    fn record_name(&mut self, e: &mut El, record: &DataRecord) -> Result<(), CodecError> {
        let (word, column, place) = match record {
            DataRecord::Set => ("set", None, None),
            DataRecord::Rel => ("rel", None, None),
            DataRecord::Columns => ("columns", None, None),
            DataRecord::Column(column) => ("column", Some(column), None),
            DataRecord::Link { row, page, shape } => ("link", None, Some((*row, *page, *shape))),
            DataRecord::Conflict { row, page, shape } => ("conflict", None, Some((*row, *page, *shape))),
            DataRecord::Key(column) => ("key", Some(column), None),
            DataRecord::KeyValue { column, row } => ("key-value", Some(column), Some((*row, 0, 0))),
            DataRecord::Rule(rule) => ("rule", Some(&rule.column), None),
        };
        self.put_str(e, at::RECORD, word)?;
        if let Some(column) = column {
            self.put_str(e, at::COLUMN, column)?;
        }
        if let Some((row, page, shape)) = place {
            Self::put_u32(e, at::ROW_REF, row, 0);
            Self::put_u32(e, at::PAGE_ID, page, 0);
            Self::put_u32(e, at::SHAPE_ID, shape, 0);
        }
        if let DataRecord::Rule(rule) = record {
            match &rule.target {
                LinkTarget::Text => self.put_str(e, at::TARGET, "text")?,
                LinkTarget::Name => self.put_str(e, at::TARGET, "name")?,
                LinkTarget::Field(label) => {
                    self.put_str(e, at::TARGET, "field")?;
                    self.put_str(e, at::LABEL, label)?;
                }
            }
        }
        Ok(())
    }
}

impl Dec<'_> {
    pub(super) fn data_markup(&mut self, e: &El, sc: &Scope<Ours>) -> Result<RecordMarkup, CodecError> {
        let mut named = Named { label: Arc::from(""), ..Named::default() };
        self.fields(e, sc, |d, n, v| {
            match n {
                at::RECORD => named.word = Some(v.into_owned()),
                at::COLUMN => named.column = Some(Arc::from(&*v)),
                at::ROW_REF => named.row = d.u32(&v)?,
                at::PAGE_ID => named.page = d.u32(&v)?,
                at::SHAPE_ID => named.shape = d.u32(&v)?,
                at::TARGET => named.target = Some(v.into_owned()),
                at::LABEL => named.label = Arc::from(&*v),
                at::UNREAD => named.unread = Some(v.into_owned()),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let _ = self.native_attrs(sc)?;
        let record = named.record().ok_or_else(|| self.bad("markup of a data record that names none"))?;
        let unread = match &named.unread {
            Some(text) => self.data_unread(text)?,
            None => Vec::new(),
        };
        let mut rest = Rest::default();
        self.children(e, sc, None, |d, child, local, csc| match local {
            el::ATTR | el::KEPT => d.rest_child(&mut rest, child, csc),
            _ => Ok(false),
        })?;
        Ok(RecordMarkup { record, attrs: rest.raw, kept: rest.kept, unread })
    }

    /// The names and shown values of an `unread` text: a name and a number for each.
    fn data_unread(&mut self, text: &str) -> Result<Vec<(Arc<str>, u32)>, CodecError> {
        let cells = self.unpack_charged(text)?;
        if cells.len() > MAX_UNREAD.saturating_mul(2) || cells.len() % 2 != 0 {
            return Err(self.bad("numbers of a data record that are not names with numbers"));
        }
        let mut out = Vec::with_capacity(cells.len() / 2);
        for pair in cells.chunks(2) {
            let (Some(Some(name)), Some(Some(value))) = (pair.first(), pair.get(1)) else {
                return Err(self.bad("numbers of a data record that are not names with numbers"));
            };
            let value = value.parse().map_err(|_| self.bad("numbers of a data record that are not names with numbers"))?;
            out.push((Arc::from(name.as_str()), value));
        }
        Ok(out)
    }
}
