//! What a document holds beside its drawing: its comments, its validation, its sets of shape data, its data sets and the stand-ins of its
//! pictures.

use std::collections::HashSet;

use diacraft_doc::data_sets::{DataRecord, DataSet, DataSets, Key, LinkTarget};
use diacraft_doc::{Comments, Document, ShapeDataSets, Validation};

use super::Figures;

impl Figures {
    pub(super) fn document_records(&mut self, doc: &Document, pictures: &mut HashSet<usize>) {
        self.comments(&doc.comments);
        self.validation(&doc.validation);
        self.shape_data_sets(&doc.shape_data_sets);
        self.data_sets(&doc.data_sets);
        if doc.stand_ins.address().is_some_and(|held| pictures.insert(held)) {
            self.media_bytes = self.media_bytes.saturating_add(doc.stand_ins.bytes());
        }
    }

    fn comments(&mut self, comments: &Comments) {
        self.raw(&comments.raw);
        self.opt(comments.part.as_ref());
        for author in comments.authors() {
            self.node();
            self.text(&author.name);
            self.text(&author.initials);
            self.raw(&author.raw);
        }
        for comment in comments.iter() {
            self.node();
            self.text(&comment.text);
            self.text(&comment.date);
            self.opt(comment.edit_date.as_ref());
            self.raw(&comment.raw);
        }
    }

    fn validation(&mut self, validation: &Validation) {
        self.opt(validation.part.as_ref());
        if let Some(properties) = &validation.properties {
            self.node();
            self.opt(properties.last_validated.as_ref());
        }
        for set in &validation.rule_sets {
            self.node();
            for text in [&set.name, &set.name_u, &set.description] {
                self.text(text);
            }
            self.kept(&set.kept);
            for rule in &set.rules {
                self.node();
                for text in [&rule.name_u, &rule.category, &rule.description, &rule.filter, &rule.test] {
                    self.text(text);
                }
                self.kept(&rule.kept);
            }
        }
        for issue in &validation.issues {
            self.node();
            self.kept(&issue.kept);
        }
        self.kept(&validation.kept);
    }

    fn shape_data_sets(&mut self, sets: &ShapeDataSets) {
        self.opt(sets.version.as_ref());
        for set in &sets.sets {
            self.node();
            self.text(&set.name);
            self.kept(&set.kept);
            for field in &set.fields {
                self.node();
                self.text(&field.row);
                self.kept(&field.kept);
                for cell in &field.cells {
                    self.node();
                    self.text(&cell.name);
                    self.opt(cell.result.as_ref());
                    self.kept(&cell.kept);
                }
            }
        }
        if let Some(log) = &sets.log {
            for list in &log.lists {
                self.node();
                self.text(&list.name);
                self.kept(&list.kept);
                for item in &list.items {
                    self.node();
                    self.text(&item.name);
                    self.kept(&item.kept);
                }
            }
            self.kept(&log.kept);
        }
        self.kept(&sets.kept);
        self.kept(&sets.defns_kept);
    }

    fn data_sets(&mut self, data: &DataSets) {
        for set in data.iter() {
            self.data_set(set);
        }
        for sort in &data.window().sorts {
            self.node();
            self.text(&sort.column);
        }
        let Some(file) = data.file_record() else { return };
        self.node();
        self.opt(file.recordsets_part.as_ref());
        self.opt(file.connections_part.as_ref());
        self.raw(&file.attrs);
        self.passthrough(&file.kept);
        self.raw(&file.connections_attrs);
        self.passthrough(&file.connections_kept);
        for connection in &file.unused_connections {
            self.node();
            self.raw(&connection.attrs);
            self.passthrough(&connection.kept);
        }
    }

    fn data_set(&mut self, set: &DataSet) {
        self.node();
        self.text(set.name());
        self.opt(set.settings().time_refreshed.as_ref());
        if let Some(source) = set.source() {
            self.node();
            self.text(&source.path);
            self.opt(source.selection.as_ref());
            self.opt(source.encoding.as_ref());
            for text in source.columns_kept.iter().flatten().chain(source.rows_left_out.iter().flatten()) {
                self.node();
                self.text(text);
            }
        }
        for column in set.columns() {
            self.node();
            for text in [&column.identity, &column.field_name, &column.display_name] {
                self.text(text);
            }
            self.opt(column.unit.as_ref());
            self.opt(column.currency.as_ref());
            self.raw(&column.raw);
        }
        if let Key::Columns(columns) = set.key() {
            for column in columns {
                self.node();
                self.text(column);
            }
        }
        for row in set.rows().iter() {
            self.node();
            for value in row.values.iter().flatten() {
                self.node();
                self.text(value);
            }
        }
        for _ in 0..set.link_count().saturating_add(set.conflicts().len()) {
            self.node();
        }
        for rule in set.link_rules() {
            self.node();
            self.text(&rule.column);
            if let LinkTarget::Field(label) = &rule.target {
                self.text(label);
            }
        }
        let Some(file) = set.file_record() else { return };
        self.node();
        self.raw(&file.attrs);
        self.passthrough(&file.kept);
        self.raw(&file.columns_attrs);
        if let Some(connection) = &file.connection {
            self.node();
            self.raw(&connection.attrs);
            self.passthrough(&connection.kept);
        }
        self.opt(file.command.as_ref());
        self.opt(file.part.as_ref());
        self.opt(file.rel_id.as_ref());
        if let Some(rows) = &file.rowset {
            self.media_bytes = self.media_bytes.saturating_add(rows.len() as u64);
        }
        for record in &file.records {
            self.node();
            if let DataRecord::Column(identity) | DataRecord::Key(identity) = &record.record {
                self.text(identity);
            }
            self.raw(&record.attrs);
            self.passthrough(&record.kept);
            for (name, _) in &record.unread {
                self.node();
                self.text(name);
            }
        }
    }
}
