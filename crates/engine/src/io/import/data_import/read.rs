//! A table read, with what the request keeps of it.

use super::{File, Request, model_type};
use diacraft_data as table;
use diacraft_doc::data_sets::{Cell, Column, ColumnType, Key, NewDataSet, Source};
use std::collections::HashSet;
use std::sync::Arc;

/// The most characters of a default name, which leaves room for the number a name that is taken gets.
const MAX_DEFAULT_NAME: usize = diacraft_doc::MAX_NAME_CHARS - 8;

/// A table read, with what the request keeps of it.
pub(crate) struct Read {
    pub selection: Option<String>,
    pub named_range: bool,
    /// The worksheet's name, which names a worksheet's import.
    pub(super) worksheet: Option<String>,
    /// What a named range or a typed range adds after the file's.
    pub(super) other: Option<String>,
    /// Every column's heading, as a data set can use it.
    pub headings: Vec<String>,
    /// Every column's type.
    pub types: Vec<table::ColumnType>,
    /// Every data row.
    pub rows: Vec<Vec<table::Cell>>,
    pub blank_formulas: usize,
    /// The places of the columns kept, in the order of the file.
    pub kept_columns: Vec<usize>,
    /// The Shape Data row name of each kept column, in the order of `kept_columns`.
    pub field_names: Vec<String>,
    /// The places of the rows kept, in the order of the file.
    pub(super) kept_rows: Vec<usize>,
    /// The values of the kept columns of every row, in each column's type: what a data set holds.
    pub(super) values: Vec<Vec<Cell>>,
    /// The places in `kept_columns` of the key's columns; empty for row order.
    pub(super) key: Vec<usize>,
}

impl Read {
    /// The headings of the key's columns; empty for row order.
    pub(crate) fn key_headings(&self) -> Vec<&str> {
        self.key.iter().filter_map(|&place| self.kept_columns.get(place)).filter_map(|&at| self.headings.get(at)).map(String::as_str).collect()
    }

    /// The name an import gives the data set: the worksheet's name for a worksheet; otherwise the file's without its extension, followed by the name of a named range or a
    /// typed range.
    pub(crate) fn default_name(&self, file: &File) -> String {
        let name = match &self.worksheet {
            Some(sheet) => sheet.clone(),
            None => {
                let stem = if file.stem.trim().is_empty() { "Data" } else { file.stem.trim() };
                match &self.other {
                    Some(other) => format!("{stem} {other}"),
                    None => stem.to_owned(),
                }
            }
        };
        let name: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_DEFAULT_NAME).collect();
        let name = name.trim();
        if name.is_empty() { "Data".to_owned() } else { name.to_owned() }
    }

    /// The data set an import makes of the table: its columns, its rows, the key and where they came from.
    pub(crate) fn into_data_set(
        self,
        request: &Request<'_>,
        file: &File,
        source: &table::Source,
        name: String,
        time_refreshed: Option<Arc<str>>,
    ) -> NewDataSet {
        let identities: Vec<Arc<str>> = self.kept_columns.iter().filter_map(|&at| self.headings.get(at)).map(|h| Arc::from(h.as_str())).collect();
        let columns: Vec<Column> = identities
            .iter()
            .zip(&self.field_names)
            .zip(&self.kept_columns)
            .map(|((identity, field), &at)| {
                let ty = self.types.get(at).copied().map_or(ColumnType::String, model_type);
                Column::new(Arc::clone(identity), field.as_str()).of_type(ty)
            })
            .collect();
        let key_names: Vec<Arc<str>> = self.key.iter().filter_map(|&place| identities.get(place)).map(Arc::clone).collect();
        let key = if key_names.is_empty() { Key::RowOrder } else { Key::Columns(key_names) };
        let kept: HashSet<usize> = self.kept_rows.iter().copied().collect();
        // A row left out is told apart as a refresh will: by its key values, or by its place.
        let rows_left_out: Vec<Vec<Arc<str>>> = self
            .values
            .iter()
            .enumerate()
            .filter(|(at, _)| !kept.contains(at))
            .map(|(at, row)| {
                if self.key.is_empty() {
                    vec![Arc::from(at.saturating_add(1).to_string())]
                } else {
                    self.key.iter().map(|&place| Arc::from(row.get(place).and_then(|v| v.as_deref()).unwrap_or_default())).collect()
                }
            })
            .collect();
        let columns_kept = (identities.len() < self.headings.len()).then(|| identities.clone());
        let source = Source {
            kind: request.kind,
            path: Arc::from(file.path.as_str()),
            selection: self.selection.as_deref().map(Arc::from),
            named_range: self.named_range,
            headers: request.headers,
            delimiter: source.delimiter(),
            encoding: source.encoding().map(|e| Arc::from(e.name())),
            columns_kept,
            rows_left_out,
        };
        let mut values = self.values;
        let rows = self.kept_rows.iter().filter_map(|&at| values.get_mut(at).map(std::mem::take)).collect();
        NewDataSet { name, source: Some(source), columns, rows, key, time_refreshed }
    }
}
