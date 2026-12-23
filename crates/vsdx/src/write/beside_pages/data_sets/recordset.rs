//! The elements of a `DataRecordSet`: its attributes, its columns, its keys, its row maps, its conflicts and its link rules.

use std::collections::{HashMap, HashSet};

use diacraft_doc::data_sets::{DataRecord, DataSet, DataSets, FileRecord, Key, Link, LinkReplace, LinkRule, LinkTarget};
use diacraft_opc::xml::{El, Node};

use super::markup::Markup;
use super::{Connections, attr, column_el, element, with_raw};

/// The attributes of a data set element.
pub(super) fn set_attrs(set: &DataSet, connections: &Connections, record: Option<&FileRecord>, rows_read: bool) -> Vec<(String, String)> {
    let settings = set.settings();
    let (connection, command) = connections.of_set.get(&set.id()).cloned().unwrap_or_default();
    let mut attrs = vec![attr("ID", set.id().to_string())];
    attrs.extend(connection.map(|id| attr("ConnectionID", id.to_string())));
    attrs.extend(command.map(|c| attr("Command", c)));
    attrs.push(attr("Name", set.name()));
    attrs.extend(settings.time_refreshed.as_deref().map(|t| attr("TimeRefreshed", t)));
    attrs.push(attr("NextRowID", set.next_row_id().to_string()));
    if rows_read && *set.key() == Key::RowOrder {
        attrs.push(attr("RowOrder", "1"));
    }
    if settings.overwrite {
        attrs.push(attr("RefreshOverwriteAll", "1"));
    }
    if settings.no_conflict_window {
        attrs.push(attr("RefreshNoReconciliationUI", "1"));
    }
    if settings.interval > 0 {
        attrs.push(attr("RefreshInterval", settings.interval.to_string()));
    }
    if settings.options != 0 {
        attrs.push(attr("Options", settings.options.to_string()));
    }
    // A save writes 0, which says the application works the checksum out again; a read-only data set keeps the one read.
    let checksum = record.and_then(|r| r.attrs.get("Checksum")).filter(|_| set.read_only().is_some()).unwrap_or("0");
    attrs.push(attr("Checksum", checksum));
    // The link replace rule: Never as 0 and Always as 1, Prompt with no attribute, or the value a file gave that counts as Prompt while the rule is that (which `with_raw` below keeps).
    match settings.replace_links {
        LinkReplace::Never | LinkReplace::Always => attrs.push(attr("ReplaceLinks", settings.replace_links.code().to_string())),
        LinkReplace::Prompt => {}
    }
    if let Some(record) = record {
        attrs = with_raw(attrs, &record.attrs);
    }
    attrs
}

/// The `Rel` and `DataColumns` elements of a data set.
pub(super) fn columns_el(
    sets: &DataSets,
    set: &DataSet,
    record: Option<&FileRecord>,
    rel_id: Option<&str>,
    language: &str,
    markup: &mut Markup<'_>,
) -> Vec<El> {
    let mut typed: Vec<El> = Vec::new();
    typed.extend(rel_id.map(|id| marked(markup, &DataRecord::Rel, element("Rel", vec![attr("r:id", id)], Vec::new()))));
    let mut columns_attrs = Vec::new();
    if let Some(sort) = sets.sort_of(set.id()) {
        columns_attrs.push(attr("SortColumn", &sort.column));
        columns_attrs.push(attr("SortAsc", if sort.ascending { "1" } else { "0" }));
    }
    if let Some(record) = record {
        columns_attrs = with_raw(columns_attrs, &record.columns_attrs);
    }
    let columns = set.columns().iter().map(|c| Node::El(marked(markup, &DataRecord::Column(c.identity.clone()), column_el(c, language)))).collect();
    typed.push(marked(markup, &DataRecord::Columns, element("DataColumns", columns_attrs, columns)));
    typed
}

/// The `PrimaryKey` elements of a data set keyed by columns: a value for each linked row.
pub(super) fn key_rows(set: &DataSet, links: &[Link], rows_read: bool, markup: &mut Markup<'_>) -> Vec<El> {
    let mut typed: Vec<El> = Vec::new();
    if rows_read && let Key::Columns(named) = set.key() {
        let by_id: HashMap<u32, &diacraft_doc::data_sets::Row> = set.rows().iter().map(|r| (r.id, &**r)).collect();
        let mut linked: Vec<u32> = links.iter().map(|l| l.row).collect();
        linked.dedup();
        for identity in named {
            let at = set.columns().iter().position(|c| c.identity == *identity);
            let values = linked
                .iter()
                .filter_map(|id| {
                    let row = by_id.get(id)?;
                    let value = at.and_then(|at| row.values.get(at)).and_then(Option::as_deref).unwrap_or_default();
                    let value = element("RowKeyValue", vec![attr("RowID", id.to_string()), attr("Value", value)], Vec::new());
                    Some(Node::El(marked(markup, &DataRecord::KeyValue { column: identity.clone(), row: *id }, value)))
                })
                .collect();
            let key = element("PrimaryKey", vec![attr("ColumnNameID", identity)], values);
            typed.push(marked(markup, &DataRecord::Key(identity.clone()), key));
        }
    }
    typed
}

/// The `RowMap` elements of the links of a data set.
pub(super) fn row_maps(links: &[Link], markup: &mut Markup<'_>) -> Vec<El> {
    links
        .iter()
        .map(|l| {
            let map = element(
                "RowMap",
                vec![attr("RowID", l.row.to_string()), attr("PageID", l.page.to_string()), attr("ShapeID", l.shape.to_string())],
                Vec::new(),
            );
            marked(markup, &DataRecord::Link { row: l.row, page: l.page, shape: l.shape }, map)
        })
        .collect()
}

/// The `RefreshConflict` elements of the conflicts of a data set that name a shape of the drawing.
pub(super) fn conflicts(set: &DataSet, present: &HashSet<(u32, u32)>, markup: &mut Markup<'_>) -> Vec<El> {
    set.conflicts()
        .iter()
        .filter(|c| present.contains(&(c.page, c.shape)))
        .map(|c| {
            let conflict = element(
                "RefreshConflict",
                vec![attr("RowID", c.row.to_string()), attr("ShapeID", c.shape.to_string()), attr("PageID", c.page.to_string())],
                Vec::new(),
            );
            marked(markup, &DataRecord::Conflict { row: c.row, page: c.page, shape: c.shape }, conflict)
        })
        .collect()
}

/// The `AutoLinkComparison` elements of the link rules of a data set, but a rule by name.
pub(super) fn link_rules(set: &DataSet, markup: &mut Markup<'_>) -> Vec<El> {
    set.link_rules()
        .iter()
        .filter_map(|r| {
            let (context, label) = match &r.target {
                LinkTarget::Text => ("1", ""),
                LinkTarget::Field(label) => ("2", &**label),
                LinkTarget::Name => return None,
            };
            let attrs = vec![attr("ColumnName", &r.column), attr("ContextType", context), attr("ContextTypeLabel", label)];
            let rule = LinkRule { column: r.column.clone(), target: r.target.clone() };
            Some(marked(markup, &DataRecord::Rule(rule), element("AutoLinkComparison", attrs, Vec::new())))
        })
        .collect()
}

/// `el` with what the file held on the record `record`.
fn marked(markup: &mut Markup<'_>, record: &DataRecord, mut el: El) -> El {
    markup.put(&mut el, record);
    el
}
