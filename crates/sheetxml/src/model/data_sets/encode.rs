//! The attributes and child elements of a `data-set` element, and the `data-columns` element it holds.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use diacraft_container::xml::El;
use diacraft_doc::data_sets::{ConflictKind, DataSet, FileRecord, Key, LinkReplace, LinkTarget};

use super::super::CodecError;
use super::super::encode::Encoder;
use super::super::vocab::{at, el};
use super::pack_cells;

impl Encoder<'_> {
    /// The `data-set` element's attributes and the raw attributes and kept nodes its record holds.
    pub(super) fn data_set_attrs(&mut self, set: &DataSet, record: Option<&FileRecord>) -> Result<El, CodecError> {
        let settings = set.settings();
        let mut e = self.elem(el::DATA_SET);
        e.attrs.push((at::ID.to_owned(), set.id().to_string()));
        self.put_req(&mut e, at::NAME, set.name())?;
        Self::put_u32(&mut e, at::NEXT_ROW, set.next_row_id(), 1);
        if let Key::Columns(named) = set.key() {
            let text = pack_cells(named.iter().map(|n| Some(&**n)));
            self.put_str(&mut e, at::KEY, &text)?;
        }
        Self::put_u32(&mut e, at::INTERVAL, settings.interval, 0);
        Self::put_flag(&mut e, at::OVERWRITE, settings.overwrite);
        Self::put_flag(&mut e, at::NO_CONFLICT_WINDOW, settings.no_conflict_window);
        if settings.replace_links != LinkReplace::Prompt {
            self.put_str(&mut e, at::REPLACE_LINKS, settings.replace_links.word())?;
        }
        Self::put_u32(&mut e, at::OPTIONS, settings.options, 0);
        self.put_opt(&mut e, at::REFRESHED, settings.time_refreshed.as_ref())?;
        if let Some(why) = set.read_only() {
            self.put_str(&mut e, at::READ_ONLY, why.word())?;
        }
        if let Some(record) = record {
            Self::put_flag(&mut e, at::FROM_FILE, true);
            self.put_opt(&mut e, at::COMMAND, record.command.as_ref())?;
            self.put_opt(&mut e, at::PART, record.part.as_ref())?;
            self.put_opt(&mut e, at::REL_ID, record.rel_id.as_ref())?;
            if let Some(bytes) = &record.rowset {
                self.guard_bytes(bytes.len())?;
                let text = STANDARD.encode(bytes);
                self.put_str(&mut e, at::ROWSET, &text)?;
            }
            self.raw_attrs(&mut e, &record.attrs)?;
            self.kept(&mut e, &record.kept)?;
        }
        Ok(e)
    }

    /// The `data-columns` element of a data set: its columns, and what the record kept of the element's attributes.
    pub(super) fn data_columns_el(&mut self, set: &DataSet, record: Option<&FileRecord>) -> Result<El, CodecError> {
        let mut columns = self.elem(el::DATA_COLUMNS);
        if let Some(record) = record {
            self.raw_attrs(&mut columns, &record.columns_attrs)?;
        }
        for column in set.columns() {
            let c = self.data_column_el(column)?;
            self.add(&mut columns, c)?;
        }
        Ok(columns)
    }

    /// The rows, links, conflicts, Link Data rules and markup of a data set, as children of `e`.
    pub(super) fn data_rows_links_into(&mut self, e: &mut El, set: &DataSet, record: Option<&FileRecord>) -> Result<(), CodecError> {
        for row in set.rows() {
            let mut r = self.elem(el::DATA_ROW);
            r.attrs.push((at::ID.to_owned(), row.id.to_string()));
            let text = pack_cells(row.values.iter().map(Option::as_deref));
            self.put_str(&mut r, at::CELLS, &text)?;
            self.add(e, r)?;
        }
        for link in set.links() {
            let mut l = self.elem(el::DATA_LINK);
            Self::put_u32(&mut l, at::ROW_REF, link.row, 0);
            Self::put_u32(&mut l, at::PAGE_ID, link.page, 0);
            Self::put_u32(&mut l, at::SHAPE_ID, link.shape, 0);
            self.add(e, l)?;
        }
        for conflict in set.conflicts() {
            let mut c = self.elem(el::DATA_CONFLICT);
            Self::put_u32(&mut c, at::ROW_REF, conflict.row, 0);
            Self::put_u32(&mut c, at::PAGE_ID, conflict.page, 0);
            Self::put_u32(&mut c, at::SHAPE_ID, conflict.shape, 0);
            Self::put_flag(&mut c, at::REPEATED, conflict.kind == ConflictKind::RowRepeated);
            self.add(e, c)?;
        }
        for rule in set.link_rules() {
            let mut r = self.elem(el::DATA_RULE);
            self.put_str(&mut r, at::COLUMN, &rule.column)?;
            match &rule.target {
                LinkTarget::Text => self.put_str(&mut r, at::TARGET, "text")?,
                LinkTarget::Name => self.put_str(&mut r, at::TARGET, "name")?,
                LinkTarget::Field(label) => {
                    self.put_str(&mut r, at::TARGET, "field")?;
                    self.put_str(&mut r, at::LABEL, label)?;
                }
            }
            self.add(e, r)?;
        }
        for markup in record.iter().flat_map(|r| r.records.iter()) {
            let m = self.data_markup_el(markup)?;
            self.add(e, m)?;
        }
        Ok(())
    }
}
