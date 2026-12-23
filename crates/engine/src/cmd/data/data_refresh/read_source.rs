//! The half of `data.configure_refresh` that reads a file: the file Change Data Source picked, or the data set's own when its key changes and rows were left out at import. A window does it
//! beside its thread ([`FileWork`](crate::FileWork)).

use std::sync::Arc;

use diacraft_doc::data_sets::{Cell, DataSet, Key, MAX_DATA_COLUMNS, Source};
use serde_json::Value;

use super::read_files::{can_read, read_again, request_of};
use crate::cmd::data_link::{file_problem, file_request};
use crate::data_import::{self, Input, Reread};
use crate::data_refresh::{self, FileMemory, Yes};
use crate::error::{Result, bad, failed, shown};

/// What `data.configure_refresh` asks of the source of a data set.
pub(in crate::cmd) struct SourceAsked {
    pub(in crate::cmd) set: Arc<DataSet>,
    /// The key the set will have.
    pub(super) key: Key,
    /// Another file for it, as the call names it.
    pub(in crate::cmd) source: Option<Value>,
}

/// The source `data.configure_refresh` gives a data set, and the data set as it was when the file was read.
pub(crate) struct SourceRead {
    pub(super) set: Arc<DataSet>,
    /// `None` leaves the source as it is.
    pub(super) source: Option<Source>,
    /// The file the caller picked, with whose yes it is.
    pub(super) picked: Option<(String, Yes)>,
}

/// Another source for a data set, as Change Data Source picks it, and the file's rows.
struct Picked {
    source: Source,
    read: Reread,
    /// The path to trust, and whose yes it is: the caller picked the file.
    path: Option<(String, Yes)>,
}

impl SourceAsked {
    fn key_changes(&self) -> bool {
        self.key != *self.set.key()
    }

    /// Whether a file must be read for it.
    pub(super) fn reads_a_file(&self) -> bool {
        self.source.is_some() || (self.key_changes() && self.set.source().is_some_and(|source| !source.rows_left_out.is_empty()))
    }

    /// Reads what there is to read. **Change Data Source records the new source, and the next refresh reads it** (until the reference's rule is read, this meanwhile).
    pub(in crate::cmd) fn read(self, files: &FileMemory) -> Result<SourceRead> {
        const ID: &str = "data.configure_refresh";
        let picked = self.source.as_ref().map(|value| new_source(&self.set, &self.key, value, ID)).transpose()?;
        let source = if self.key_changes() {
            rekeyed_source(files, &self.set, &self.key, picked.as_ref(), ID)?
        } else {
            picked.as_ref().map(|p| p.source.clone())
        };
        Ok(SourceRead { set: self.set, source, picked: picked.and_then(|p| p.path) })
    }
}

/// Reads the file the object `value` names for the columns of `set`, and makes the source the set keeps for it: the columns are matched by identity. The key `key`, which
/// the set will have, must be in it.
fn new_source(set: &DataSet, key: &Key, value: &Value, cmd: &str) -> Result<Picked> {
    let wrong = || bad(cmd, "`source` must be an object {kind, path or bytes, selection, named_range, headers, delimiter, encoding}");
    let Value::Object(object) = value else { return Err(wrong()) };
    const KEYS: [&str; 8] = ["kind", "path", "bytes", "selection", "named_range", "headers", "delimiter", "encoding"];
    if object.keys().any(|k| !KEYS.contains(&k.as_str())) {
        return Err(wrong());
    }
    let request = file_request(value, cmd)?;
    let file = data_import::load(&request).map_err(|e| file_problem(cmd, None, e))?;
    let read = data_import::reread(&request, &file, set.columns()).map_err(|e| file_problem(cmd, Some(&file), e))?;
    if read.gone.len() == set.columns().len() {
        return Err(failed(cmd, "the file has none of the data set's columns"));
    }
    if let Key::Columns(named) = key
        && let Some(missing) = named.iter().find(|identity| read.gone.contains(identity))
    {
        return Err(failed(cmd, format!("the key column \"{}\" is not in that file: give another key too", shown(missing))));
    }
    let present: Vec<Arc<str>> = set.columns().iter().filter(|c| !read.gone.contains(&c.identity)).map(|c| Arc::clone(&c.identity)).collect();
    let columns_kept = (read.headings.len() > present.len()).then_some(present);
    // The rows left out at import are told apart by their key values. A place in the old file means nothing in another.
    let rows_left_out = match (set.source(), set.key()) {
        (Some(old), Key::Columns(_)) => old.rows_left_out.clone(),
        _ => Vec::new(),
    };
    let source = Source {
        kind: request.kind,
        path: Arc::from(file.path.as_str()),
        selection: read.selection.as_deref().map(Arc::from),
        named_range: read.named_range,
        headers: request.headers,
        delimiter: read.delimiter,
        encoding: read.encoding.map(Arc::from),
        columns_kept,
        rows_left_out,
    };
    let path = matches!(request.input, Input::Path(_)).then(|| (file.path.clone(), Yes::of_the_caller()));
    Ok(Picked { source, read, path })
}

/// The rows left out at import told apart by the key `key` instead of the key the set has: `rows` are the file's rows, among which the old key finds them.
fn left_out_by(set: &DataSet, key: &Key, entries: &[Vec<Arc<str>>], rows: &[Vec<Cell>]) -> Vec<Vec<Arc<str>>> {
    let places: Vec<usize> = match key {
        Key::RowOrder => Vec::new(),
        Key::Columns(named) => {
            named.iter().filter_map(|identity| set.columns().iter().position(|c| c.identity == *identity)).take(MAX_DATA_COLUMNS).collect()
        }
    };
    data_refresh::left_out(set, entries, rows)
        .into_iter()
        .zip(rows)
        .enumerate()
        .filter(|(_, (out, _))| *out)
        .map(|(at, (_, row))| match key {
            Key::RowOrder => vec![Arc::from(at.saturating_add(1).to_string())],
            Key::Columns(_) => places.iter().map(|&place| Arc::from(row.get(place).and_then(|v| v.as_deref()).unwrap_or_default())).collect(),
        })
        .collect()
}

/// The source of `set` with the rows left out told apart by `key`, which needs the file's rows: those of `picked` for another file, else those the set's own file holds, which must be
/// one the session may read.
fn rekeyed_source(files: &FileMemory, set: &DataSet, key: &Key, picked: Option<&Picked>, cmd: &str) -> Result<Option<Source>> {
    let source = picked.map(|p| &p.source).or_else(|| set.source());
    let Some(source) = source else { return Ok(None) };
    if source.rows_left_out.is_empty() {
        return Ok(picked.map(|p| p.source.clone()));
    }
    let own;
    let rows = match picked {
        Some(picked) => &picked.read.rows,
        None => {
            if !can_read(&source.path) {
                // A program that holds no path (the browser) reads the file only when it is handed over, which refreshing first does not do.
                return Err(failed(
                    cmd,
                    "the rows left out at import can only be told apart again by reading the file, and this program has no path to read it from: choose the file again with Change Data Source",
                ));
            }
            let Some(read) = files.read_trusted(&source.path, || read_again(&request_of(source, None), set)) else {
                return Err(failed(cmd, "the rows left out at import can only be told apart again by reading the file: refresh the data set first"));
            };
            own = read.map_err(|said| failed(cmd, said))?.rows;
            &own
        }
    };
    let rows_left_out = left_out_by(set, key, &source.rows_left_out, rows);
    Ok(Some(Source { rows_left_out, ..source.clone() }))
}
