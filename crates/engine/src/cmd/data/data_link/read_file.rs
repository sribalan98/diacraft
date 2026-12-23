//! The half of `data.import` and `data.preview` that reads the file. It needs nothing of the session, so a window does it beside its thread ([`FileWork`](crate::FileWork)).

use diacraft_data::{Encoding, PREVIEW_ROWS};
use diacraft_doc::data_sets::{MAX_DATA_ROWS, NewDataSet};
use serde_json::{Value, json};

use super::{ROWS_ANSWER_BYTES, file_problem, file_request, notes};
use crate::cmd::optional_text;
use crate::cmd::params::optional_count;
use crate::data_import::{self, Input, Problem};
use crate::data_refresh::Yes;
use crate::error::Result;
use crate::file::FileStamp;

/// The most characters of one value `data.preview` answers: it shows what a table holds, and the import keeps every value whole.
const PREVIEW_CHARS: usize = 1_024;

/// What `data.import` read of a file.
pub(crate) struct ImportRead {
    /// The data set the import makes. Its time is the time of the import, which the session's clock tells.
    pub(super) new: NewDataSet,
    pub(super) blank_formulas: usize,
    /// The file the caller picked, with whose yes it is: it may be read again for the rest of the session without asking. Bytes in the call name no file.
    pub(super) picked: Option<(String, Yes)>,
}

/// What `data.preview` read of a file.
pub(crate) struct PreviewRead {
    pub(super) answer: Value,
    /// The name an import would ask for, which a data set of the drawing may have; `None` when the reader refused the file.
    pub(super) name: Option<String>,
    pub(in crate::cmd) stamp: Option<FileStamp>,
}

impl ImportRead {
    /// The columns and the rows of the data set.
    pub(in crate::cmd) fn size(&self) -> (usize, usize) {
        (self.new.columns.len(), self.new.rows.len())
    }
}

/// Reads the file `p` names as `data.import` imports it.
pub(in crate::cmd) fn import(p: &Value) -> Result<ImportRead> {
    const ID: &str = "data.import";
    let request = file_request(p, ID)?;
    let name = optional_text(p, "name", ID)?;
    let file = data_import::load(&request).map_err(|e| file_problem(ID, None, e))?;
    let source = data_import::open(&request, &file).map_err(|e| file_problem(ID, Some(&file), e))?;
    let read = data_import::read(&request, &source).map_err(|e| file_problem(ID, Some(&file), e))?;
    let blank_formulas = read.blank_formulas;
    let name = name.map_or_else(|| read.default_name(&file), str::to_owned);
    let picked = matches!(request.input, Input::Path(_)).then(|| (file.path.clone(), Yes::of_the_caller()));
    Ok(ImportRead { new: read.into_data_set(&request, &file, &source, name, None), blank_formulas, picked })
}

/// Reads the file `p` names as `data.preview` shows it.
pub(in crate::cmd) fn preview(p: &Value) -> Result<PreviewRead> {
    const ID: &str = "data.preview";
    let request = file_request(p, ID)?;
    let name = optional_text(p, "name", ID)?;
    let count = optional_count(p, "count", MAX_DATA_ROWS, ID)?.unwrap_or(PREVIEW_ROWS);
    let file = data_import::load(&request).map_err(|e| file_problem(ID, None, e))?;
    // A file the reader refuses is an answer, with the tables it could list.
    let refusal = |source: Option<&diacraft_data::Source>, words: String| PreviewRead {
        answer: json!({"kind": request.kind.word(), "path": file.path, "choices": source.map(choices_answer).unwrap_or_default(), "refusal": words}),
        name: None,
        stamp: file.stamp,
    };
    let source = match data_import::open(&request, &file) {
        Ok(source) => source,
        Err(Problem::Reader(words)) => return Ok(refusal(None, words)),
        Err(e) => return Err(file_problem(ID, Some(&file), e)),
    };
    let read = match data_import::read(&request, &source) {
        Ok(read) => read,
        Err(Problem::Reader(words)) => return Ok(refusal(Some(&source), words)),
        Err(e) => return Err(file_problem(ID, Some(&file), e)),
    };
    let wanted = name.map_or_else(|| read.default_name(&file), str::to_owned);
    let key = match read.key_headings() {
        columns if columns.is_empty() => json!({"by": "row_order"}),
        columns => json!({"by": "columns", "columns": columns}),
    };
    let answer = json!({
        "kind": request.kind.word(),
        "path": file.path,
        "name": wanted,
        "choices": choices_answer(&source),
        "selection": read.selection,
        "named_range": read.named_range,
        "headers": request.headers,
        "delimiter": source.delimiter().map(String::from),
        "encoding": source.encoding().map(Encoding::name),
        "encoding_label": source.encoding().map(Encoding::label),
        "columns": columns_answer(&read),
        "rows": preview_rows(&read, count),
        "row_count": read.rows.len(),
        "column_count": read.headings.len(),
        "key": key,
        "blank_formulas": read.blank_formulas,
        "notes": notes(read.blank_formulas),
        "refusal": Value::Null,
    });
    Ok(PreviewRead { answer, name: Some(wanted), stamp: file.stamp })
}

/// The tables the file holds, as a preview lists them.
fn choices_answer(source: &diacraft_data::Source) -> Vec<Value> {
    source
        .choices()
        .iter()
        .map(|choice| {
            let kind = match choice.kind {
                diacraft_data::SourceKind::Text => "text",
                diacraft_data::SourceKind::Worksheet => "worksheet",
                diacraft_data::SourceKind::NamedRange => "named_range",
            };
            json!({"kind": kind, "name": choice.name, "sheet": choice.sheet, "scope": choice.scope})
        })
        .collect()
}

/// Every column of the table, and whether an import would keep it.
fn columns_answer(read: &data_import::Read) -> Vec<Value> {
    read.headings
        .iter()
        .zip(&read.types)
        .enumerate()
        .map(|(at, (heading, &ty))| {
            let kept = read.kept_columns.iter().position(|&k| k == at);
            let field_name = kept.and_then(|place| read.field_names.get(place));
            json!({"heading": heading, "field_name": field_name, "type": data_import::model_type(ty).word(), "kept": kept.is_some()})
        })
        .collect()
}

/// A value of a preview's row, cut at [`PREVIEW_CHARS`].
fn preview_value(cell: &diacraft_data::Cell, ty: diacraft_data::ColumnType) -> Value {
    match cell.typed(ty) {
        diacraft_data::Cell::Blank => Value::Null,
        typed => Value::String(typed.display().chars().take(PREVIEW_CHARS).collect()),
    }
}

/// The first `count` data rows of a preview, each value as its column's type shows it: no more than [`ROWS_ANSWER_BYTES`] of values together.
fn preview_rows(read: &data_import::Read, count: usize) -> Vec<Vec<Value>> {
    let mut rows = Vec::new();
    let mut spent = 0_usize;
    for row in read.rows.iter().take(count) {
        let values: Vec<Value> = row.iter().zip(&read.types).map(|(cell, &ty)| preview_value(cell, ty)).collect();
        spent = spent.saturating_add(values.iter().map(|v| v.as_str().map_or(4, str::len)).sum());
        if spent > ROWS_ANSWER_BYTES && !rows.is_empty() {
            break;
        }
        rows.push(values);
    }
    rows
}
