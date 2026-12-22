//! Link data from a file, the data sets of a drawing: `data.sets`, `data.rows`, `data.set`, `data.columns` and `data.view`, and `data.preview` and `data.import`, which read a
//! file into one. The rules are parts A and B and `docs/commands/data.md`, "Data sets". The model is
//! [`diacraft_doc::data_sets`]; reading a file into it is [`crate::data_import`], and linking rows to shapes `data_linking.rs`.
//!
//! Each command that changes a data set is one undo step, named it, and answers the data sets it changed. `data.view` sets the External Data window's state, which is view
//! state: it is no undo step. `data.preview` only reads.

mod column_settings;

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use diacraft_data::{Encoding, PREVIEW_ROWS};
use diacraft_doc::Document;
use diacraft_doc::data_sets::{
    Column, ColumnType, DataSet, DataSetError, DataSets, Key, LinkReplace, MAX_DATA_COLUMNS, MAX_DATA_ROWS, MAX_DATA_SETS, Sort, Source, SourceKind,
    WindowState,
};
use serde_json::{Map, Value, json};

use crate::Session;
use crate::cmd::params::{optional_bool, optional_whole};
use crate::cmd::{CommandSpec, has_document, optional_text, required_text, required_u32};
use crate::data_import::{self, Input, KeyChoice, Problem, Request};
use crate::draw::{data_linking, shapedata};
use crate::error::{EngineError, Result, bad, failed};
use column_settings::columns;

/// The rows `data.rows` answers when `count` is not given.
const ROWS_ANSWERED: usize = 1_000;

/// The most characters of one value `data.preview` answers: it shows what a table holds, and the import keeps every value whole.
const PREVIEW_CHARS: usize = 1_024;

/// Most bytes of values `data.rows` answers at once: a longer table is read in parts (`more`).
const ROWS_ANSWER_BYTES: usize = 8 * 1024 * 1024;

// The names of the undo steps. Data Properties is the step after a change of the link replace rule.
const RENAME_STEP: &str = "Rename Data Set";
const REMOVE_STEP: &str = "Remove Data Set";
const REPLACE_RULE_STEP: &str = "Data Properties";
const COLUMN_STEP: &str = "Column Settings";
const IMPORT_STEP: &str = "Link Data to Shapes";
/// The one step of an import that linked a shape: the import, the links, the fields and the graphics.
const QUICK_STEP: &str = "Quick Link";

// ------------------------------------------------------------------------------------------------------------ data.columns

/// One change a `data.columns` call makes.
enum ColumnChange<'a> {
    DisplayName(&'a str),
    ResetName,
    Visible(bool),
    Order(usize),
    Width(u32),
    Type(ColumnType),
    /// `None` is a plain number.
    Unit(Option<&'a str>),
    Currency(&'a str),
    Calendar(u32),
    /// `None` takes the language away.
    Language(Option<&'a str>),
    Hyperlink(bool),
}

#[expect(clippy::too_many_lines, reason = "command table")]
pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "data.import",
            "Import Data",
            ["Data", "External Data"],
            None,
            "kind: text, csv for a text file (.csv, .tsv or .txt) or xlsx for a workbook (.xlsx or .xlsm); path: text, optional. The file to read, at \
             most 16 MiB, or with `bytes` the file's name; bytes: text, optional, the file's bytes in base64, read instead of a file; selection: text, \
             optional. A workbook's worksheet, named range or range such as Sheet1!A1:D20 (default the first worksheet); named_range: true or false, \
             optional. Whether the selection is a named range, which a worksheet of the same name does not stand for (default false, needs a \
             selection); headers: true or false, optional, whether the first row holds the headings (default true); delimiter: text, optional. A text \
             file's, one character or comma, semicolon or tab (default told from the file); encoding: text, optional, a text file's, utf-8, utf-16 or \
             windows-1252 (default told from the file); columns: array of texts, optional. The headings of the columns to keep (default all); filter: \
             array of whole numbers, optional, the data rows to keep, counted from 1 (default all); key: text or array of texts, optional. It is \
             row_order, or the headings of the columns that together tell the rows apart (default the first column whose values are all there and all \
             different, else row order); name: text, optional. The data set's name (default the file's name without its extension, and the sheet or \
             range when it is not the first worksheet), numbered when another data set has it; quick_link: true or false, optional. Whether to link \
             rows to the shapes of the page whose text is a value of the data, the way Quick Import does, and give the shapes their data graphic \
             (default false). The rows are linked by the first column from the left in which a value is the text of a shape; page: whole number, \
             optional. The id of the page quick_link looks at (default: the first page that is not a background), only with quick_link. Give `path` or \
             `bytes`. One undo step called Link Data to Shapes, and the tab of the data set made comes to the front. With quick_link and a shape linked \
             the step is called Quick Link and holds the import, the links, the fields and the graphics. Answers {changed, set, sets, blank_formulas, \
             notes}. Its set is the id of the data set made, and with quick_link quick is {page, column, linked, graphics}. There column is the heading \
             of the column the rows were linked by (null for none), and refused says why a link that was refused left the import as it was",
            has_document,
            import
        ),
        cmd!(
            query "data.preview",
            "Preview Data Import",
            ["Data", "External Data"],
            None,
            "kind: text, csv for a text file or xlsx for a workbook; path: text, optional. The file to read, at most 16 \
             MiB, or with `bytes` the file's name; bytes: text, optional. The file's bytes in base64, read instead of a \
             file; selection: text, optional, a workbook's worksheet, named range or range (default the first worksheet); \
             named_range: true or false, optional. Whether the selection is a named range, which a worksheet of the same \
             name does not stand for (default false, needs a selection); headers: true or false, optional. Whether the \
             first row holds the headings (default true); delimiter: text, optional, a text file's, one character or comma, \
             semicolon or tab (default told from the file); encoding: text, optional. A text file's, utf-8, utf-16 or \
             windows-1252 (default told from the file); columns: array of texts, optional, the headings of the columns an \
             import would keep; filter: array of whole numbers, optional. The data rows an import would keep, counted from \
             1; key: text or array of texts, optional, the key an import would take; name: text, optional, the name an \
             import would give; count: whole number, optional. The number of the first data rows to answer (default 20, at \
             most 16384, and fewer when their values are long). Changes nothing. Answers {kind, path, name, choices, \
             selection, named_range, headers, delimiter, encoding, encoding_label, columns, rows, row_count, column_count, \
             key, blank_formulas, notes, refusal}. Its choices are the file's tables as {kind, name, sheet, scope}, columns \
             are every column as {heading, field_name, type, kept}, rows are the first data rows, and key is the key an \
             import would take. A file the reader refuses answers {kind, path, choices, refusal} with the reader's words",
            has_document,
            preview
        ),
        cmd!(
            query "data.sets",
            "Data Sets",
            ["Data", "External Data"],
            None,
            "none",
            has_document,
            sets
        ),
        cmd!(
            query "data.rows",
            "Data Set Rows",
            ["Data", "External Data"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; from: whole number, optional. The \
             number of rows to pass over before the first one answered (default 0); count: whole number, \
             optional, the most rows to answer (default 1000, at most 16384). Answers {set, from, total, columns, \
             rows, more}. Its columns are the identities as the window orders them, and each row is {id, values, \
             shapes} with a value or null for each column and the shapes linked to the row as {page, shape}",
            has_data_set,
            rows
        ),
        cmd!(
            "data.set",
            "Data Set Settings",
            ["Data", "External Data"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; \
             rename: text, optional, the name the data set takes, which no other data set has, ignoring case. One undo step called Rename Data Set; \
             remove: true, optional, takes the data set out with its rows, columns, links and conflicts. The linked shapes stay, with their fields and values and DataLinked 0. \
             One undo step called Remove Data Set; \
             replace_links: never, always or prompt, optional, what linking a row to a shape that is linked to another row of the set does. One undo step called Data Properties. \
             Give one of rename, remove and replace_links. Answers {changed, sets}, and removed with the id after a remove",
            has_data_set,
            set
        ),
        cmd!(
            "data.columns",
            "Column Settings",
            ["Data", "External Data"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; \
             column: text, the identity of a column of the set as data.sets lists it; \
             display_name: text, optional. The heading the window and the linked fields show, which no other column of the set shows, ignoring case; \
             reset_name: true, optional, gives the column its identity back as its heading; \
             visible: true or false, optional. Whether the window shows the column; \
             order: whole number, optional. The column's place in the window counted from 0; \
             width: whole number, optional, the column's width in pixels, 16 to 2000; \
             type: text, optional, string, fixed_list, number, boolean, variable_list, date, duration or currency; \
             unit: text or null, optional. For a number column the code of a length or an angle (IN_F, IN, F_I, FT, YD, MI_F, MI, MM, CM, M, KM, PT, P, C, D, DEG or RAD) or null for a plain number. For a duration column it is EW, ED, EH, EM or ES; \
             currency: text, optional, for a currency column a currency code such as EUR; \
             calendar: whole number, optional. For a date column 0 to 13 as shapedata.types lists them; \
             lang_id: text or null, optional. For a string, fixed_list, variable_list or date column a language tag such as en-US, or null for none; \
             hyperlink: true or false, optional, for a string column. \
             Give at least one of them but set and column, and not both display_name and reset_name. unit, currency, calendar, lang_id and hyperlink are checked against the type the call leaves the column with. The changes of a call are one undo step called Column Settings. Answers {changed, sets}",
            has_data_set,
            columns
        ),
        cmd!(
            "data.view",
            "External Data View",
            ["Data", "External Data"],
            None,
            "order: array of whole numbers, optional, ids of data sets in the order of the window's tabs, the others follow them; \
             active: whole number or null, optional. The id of the data set whose tab is in front, or null for none; sort: object, \
             optional. {set, column, ascending}, where column is a column's identity, or null for the original order, and ascending \
             is true when left out; refresh_on_open: true or false, optional, whether Refresh Data shows when the drawing opens. The \
             window's state of the drawing, saved with it: no undo step. Answers {changed, order, active, sorts, refresh_on_open}",
            has_data_set,
            view
        ),
    ]
}

pub(in crate::cmd) fn has_data_set(s: &Session) -> std::result::Result<(), String> {
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    if doc.data_sets.is_empty() { Err("the drawing holds no data set".to_owned()) } else { Ok(()) }
}

// ------------------------------------------------------------------------------------------------------------ the answers

pub(in crate::cmd) fn no_set(cmd: &str, id: u32) -> EngineError {
    bad(cmd, DataSetError::NoSuchSet(id).to_string())
}

pub(in crate::cmd) fn data_set<'a>(sets: &'a DataSets, id: u32, cmd: &str) -> Result<&'a Arc<DataSet>> {
    sets.get(id).ok_or_else(|| no_set(cmd, id))
}

/// A refusal of the model, in its words: a cap it holds the drawing to is a failure, anything else a mistake in what was asked.
pub(in crate::cmd) fn refused(cmd: &str, error: &DataSetError) -> EngineError {
    match error {
        DataSetError::TooManySets
        | DataSetError::TooManyColumns
        | DataSetError::TooManyRows
        | DataSetError::TooManyLinks
        | DataSetError::IdsExhausted
        | DataSetError::ReadOnly(_) => failed(cmd, error.to_string()),
        _ => bad(cmd, error.to_string()),
    }
}

fn source_answer(source: &Source) -> Value {
    json!({
        "kind": source.kind.word(),
        "path": &*source.path,
        "selection": source.selection.as_deref(),
        "named_range": source.named_range,
        "headers": source.headers,
        "delimiter": source.delimiter.map(String::from),
        "encoding": source.encoding.as_deref(),
        "columns_kept": source.columns_kept.as_ref().map(|columns| columns.iter().map(|c| &**c).collect::<Vec<_>>()),
        "rows_left_out": source.rows_left_out.len(),
    })
}

fn column_answer(column: &Column) -> Value {
    json!({
        "identity": &*column.identity,
        "field_name": &*column.field_name,
        "display_name": &*column.display_name,
        "type": column.kind.word(),
        "order": column.order,
        "width": column.width,
        "visible": column.visible,
        "unit": column.unit.as_deref(),
        "currency": column.currency.as_deref(),
        "calendar": column.calendar,
        "lang_id": column.language(),
        "hyperlink": column.hyperlink,
    })
}

/// One data set as `data.sets` lists it, and as a command that changed it answers it.
pub(in crate::cmd) fn set_answer(sets: &DataSets, set: &DataSet) -> Value {
    let settings = set.settings();
    let key = match set.key() {
        Key::RowOrder => json!({"by": "row_order"}),
        Key::Columns(columns) => json!({"by": "columns", "columns": columns.iter().map(|c| &**c).collect::<Vec<_>>()}),
    };
    json!({
        "id": set.id(),
        "name": set.name(),
        "source": set.source().map(source_answer),
        "columns": set.columns_in_window().into_iter().map(column_answer).collect::<Vec<_>>(),
        "key": key,
        "rows": set.rows().len(),
        "linked_rows": set.linked_row_count(),
        "conflicts": set.conflicts().len(),
        "time_refreshed": settings.time_refreshed.as_deref(),
        "settings": {
            "interval": settings.interval,
            "overwrite": settings.overwrite,
            "no_conflict_window": settings.no_conflict_window,
            "replace_links": settings.replace_links.word(),
            "options": settings.options,
        },
        "shown": settings.shown_in_window(),
        "sort": sets.sort_of(set.id()).map(sort_answer),
    })
}

fn sort_answer(sort: &Sort) -> Value {
    json!({"set": sort.set, "column": &*sort.column, "ascending": sort.ascending})
}

fn sets(s: &mut Session, _: &Value) -> Result<Value> {
    let doc = s.document_or("data.sets")?;
    let all = &doc.data_sets;
    let list: Vec<Value> = all.iter().map(|set| set_answer(all, set)).collect();
    Ok(json!({"sets": list, "order": all.tab_order(), "active": all.active()}))
}

fn rows(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.rows";
    let id = required_u32(p, "set", ID)?;
    let from = optional_whole(p, "from", ID)?.map_or(0, |n| usize::try_from(n).unwrap_or(usize::MAX));
    let count = optional_whole(p, "count", ID)?.map_or(ROWS_ANSWERED, |n| usize::try_from(n).unwrap_or(usize::MAX)).min(MAX_DATA_ROWS);
    let doc = s.document_or(ID)?;
    let set = data_set(&doc.data_sets, id, ID)?;
    // The values of each row in the order the window shows the columns.
    let mut places: Vec<(u32, usize, &Column)> = set.columns().iter().enumerate().map(|(i, c)| (c.order, i, c)).collect();
    places.sort_by_key(|&(order, i, _)| (order, i));
    let linked = set.shapes_by_row();
    let mut answered = Vec::new();
    let mut spent = 0_usize;
    for row in set.rows().iter().skip(from).take(count) {
        let values: Vec<Option<&str>> = places.iter().map(|&(_, i, _)| row.values.get(i).and_then(|v| v.as_deref())).collect();
        spent = spent.saturating_add(values.iter().map(|v| v.map_or(4, str::len)).sum());
        if spent > ROWS_ANSWER_BYTES && !answered.is_empty() {
            break;
        }
        let shapes: Vec<Value> = linked.get(&row.id).into_iter().flatten().map(|&(page, shape)| json!({"page": page, "shape": shape})).collect();
        answered.push(json!({"id": row.id, "values": values, "shapes": shapes}));
    }
    let more = from.saturating_add(answered.len()) < set.rows().len();
    let names: Vec<&str> = places.iter().map(|&(_, _, c)| &*c.identity).collect();
    Ok(json!({"set": id, "from": from, "total": set.rows().len(), "columns": names, "rows": answered, "more": more}))
}

// ------------------------------------------------------------------------------------------------------------ data.import and data.preview

/// What the two commands that read a file are asked for.
pub(in crate::cmd) fn file_request<'a>(p: &'a Value, cmd: &str) -> Result<Request<'a>> {
    let word = required_text(p, "kind", cmd)?;
    let kind = [SourceKind::Csv, SourceKind::Xlsx]
        .into_iter()
        .find(|k| k.word().eq_ignore_ascii_case(word))
        .ok_or_else(|| bad(cmd, "`kind` must be csv or xlsx"))?;
    let path = optional_text(p, "path", cmd)?;
    let input = match (optional_text(p, "bytes", cmd)?, path) {
        (Some(base64), name) => Input::Bytes { base64, name },
        (None, Some(path)) => Input::Path(path),
        (None, None) => return Err(bad(cmd, "give `path` or `bytes`")),
    };
    let delimiter = match optional_text(p, "delimiter", cmd)? {
        None => None,
        Some(word) => Some(delimiter_of(word).ok_or_else(|| bad(cmd, "`delimiter` must be one character, or comma, semicolon or tab"))?),
    };
    let encoding = match optional_text(p, "encoding", cmd)? {
        None => None,
        Some(name) => Some(Encoding::from_name(name).ok_or_else(|| bad(cmd, "`encoding` must be utf-8, utf-16 or windows-1252"))?),
    };
    if kind == SourceKind::Xlsx && (delimiter.is_some() || encoding.is_some()) {
        return Err(bad(cmd, "`delimiter` and `encoding` are for a text file"));
    }
    let selection = optional_text(p, "selection", cmd)?;
    let named_range = optional_bool(p, "named_range", cmd)?.unwrap_or(false);
    if named_range && (selection.is_none() || kind != SourceKind::Xlsx) {
        return Err(bad(cmd, "`named_range` says that the `selection` of a workbook is a named range: give both"));
    }
    Ok(Request {
        kind,
        input,
        selection,
        named_range,
        headers: optional_bool(p, "headers", cmd)?.unwrap_or(true),
        delimiter,
        encoding,
        columns: columns_wanted(p, cmd)?,
        rows: rows_wanted(p, cmd)?,
        key: key_wanted(p, cmd)?,
    })
}

/// One character, or the word for the usual ones.
fn delimiter_of(word: &str) -> Option<char> {
    let named = [("comma", ','), ("semicolon", ';'), ("tab", '\t')];
    if let Some(&(_, c)) = named.iter().find(|(name, _)| name.eq_ignore_ascii_case(word)) {
        return Some(c);
    }
    let mut characters = word.chars();
    characters.next().filter(|_| characters.next().is_none())
}

/// The texts of the array `value`, no longer than a table has columns.
pub(in crate::cmd) fn headings_in<'a>(value: &'a Value, key: &str, cmd: &str) -> Result<Vec<&'a str>> {
    let wrong = || bad(cmd, format!("`{key}` must be an array of at most {MAX_DATA_COLUMNS} headings"));
    let Value::Array(items) = value else { return Err(wrong()) };
    if items.len() > MAX_DATA_COLUMNS {
        return Err(wrong());
    }
    items.iter().map(|v| v.as_str().ok_or_else(wrong)).collect()
}

fn columns_wanted<'a>(p: &'a Value, cmd: &str) -> Result<Option<Vec<&'a str>>> {
    p.get("columns").filter(|v| !v.is_null()).map(|v| headings_in(v, "columns", cmd)).transpose()
}

fn rows_wanted(p: &Value, cmd: &str) -> Result<Option<Vec<u32>>> {
    let Some(value) = p.get("filter").filter(|v| !v.is_null()) else { return Ok(None) };
    let wrong = || bad(cmd, format!("`filter` must be an array of at most {MAX_DATA_ROWS} row numbers"));
    let Value::Array(items) = value else { return Err(wrong()) };
    if items.len() > MAX_DATA_ROWS {
        return Err(wrong());
    }
    items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)).collect::<Result<_>>().map(Some)
}

fn key_wanted<'a>(p: &'a Value, cmd: &str) -> Result<KeyChoice<'a>> {
    match p.get("key") {
        None | Some(Value::Null) => Ok(KeyChoice::Suggested),
        Some(Value::String(word)) if word == "row_order" => Ok(KeyChoice::RowOrder),
        Some(value @ Value::Array(_)) => Ok(KeyChoice::Columns(headings_in(value, "key", cmd)?)),
        Some(_) => Err(bad(cmd, "`key` must be row_order or an array of headings")),
    }
}

/// A problem with a file, as the command refuses it: the reader's words name the file.
pub(in crate::cmd) fn file_problem(cmd: &str, file: Option<&data_import::File>, problem: Problem) -> EngineError {
    match (problem, file) {
        (Problem::Asked(words), _) => bad(cmd, words),
        (Problem::Unreadable(words), _) => failed(cmd, words),
        (Problem::Reader(words), Some(file)) => bad(cmd, format!("{}: {words}", file.shown)),
        (Problem::Reader(words), None) => bad(cmd, words),
    }
}

/// What a person is told beside the table: the formula cells that had no saved result.
pub(in crate::cmd) fn notes(blank_formulas: usize) -> Vec<String> {
    match blank_formulas {
        0 => Vec::new(),
        1 => vec!["1 formula cell had no saved result and was read as blank".to_owned()],
        n => vec![format!("{n} formula cells had no saved result and were read as blank")],
    }
}

/// The time of an import as a data set keeps it, `YYYY-MM-DDThh:mm:ss` in UTC, from seconds since 1970. A civil date and time, through jiff.
pub(in crate::cmd) fn time_text(seconds: i64) -> Option<Arc<str>> {
    let at = jiff::civil::DateTime::constant(1970, 1, 1, 0, 0, 0, 0).checked_add(jiff::SignedDuration::from_secs(seconds)).ok()?;
    jiff::fmt::strtime::format("%Y-%m-%dT%H:%M:%S", at).ok().map(Arc::from)
}

fn import(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.import";
    let request = file_request(p, ID)?;
    let name = optional_text(p, "name", ID)?;
    let file = data_import::load(&request).map_err(|e| file_problem(ID, None, e))?;
    let source = data_import::open(&request, &file).map_err(|e| file_problem(ID, Some(&file), e))?;
    let read = data_import::read(&request, &source).map_err(|e| file_problem(ID, Some(&file), e))?;
    let blank_formulas = read.blank_formulas;
    let name = name.map_or_else(|| read.default_name(&file), str::to_owned);
    // A file the person picked may be read again for the rest of the session without asking. Bytes in the call name no file.
    let picked = matches!(request.input, Input::Path(_)).then(|| file.path.clone());
    let new = read.into_data_set(&request, &file, &source, name, s.now().and_then(time_text));
    let page = quick_page(s, p, ID)?;
    let above = page.map_or(0, |page| s.id_floor(page));
    let (id, quick) = s.edit_named(
        IMPORT_STEP,
        |doc| {
            let sets = Arc::make_mut(&mut doc.data_sets);
            let id = sets.add(new).map_err(|e| refused(ID, &e))?;
            // The new data set's tab is the last, and comes to the front.
            let mut window = sets.window().clone();
            window.active = Some(id);
            sets.set_window(window);
            // The import stands whatever comes of the link.
            let quick = page.map(|page| data_linking::quick_link(doc, page, id, above).map_err(|e| e.into_engine(ID))).transpose()?;
            Ok(((id, quick), true))
        },
        |_, (_, quick)| quick.as_ref().filter(|quick| quick.linked_any()).map(|_| QUICK_STEP),
    )?;
    if let (Some(page), Some(highest)) = (page, quick.as_ref().and_then(data_linking::Quick::highest)) {
        s.note_id(page, highest);
    }
    if let Some(path) = picked {
        s.data_files_mut().trust(&path);
    }
    let doc = s.document_or(ID)?;
    let set = data_set(&doc.data_sets, id, ID)?;
    let mut answer = json!({"changed": true, "set": id, "sets": [set_answer(&doc.data_sets, set)], "blank_formulas": blank_formulas, "notes": notes(blank_formulas)});
    if let (Some(page), Some(quick)) = (page, &quick) {
        answer["quick"] = crate::cmd::data_linking::quick_answer(doc, id, page, quick);
    }
    Ok(answer)
}

/// The page `quick_link` looks at: the one named, else the first that is not a background. None without `quick_link`, which `page` does not go without.
fn quick_page(s: &Session, p: &Value, cmd: &str) -> Result<Option<u32>> {
    let asked = optional_bool(p, "quick_link", cmd)?.unwrap_or(false);
    let page = optional_whole(p, "page", cmd)?;
    if !asked {
        return page.map_or(Ok(None), |_| Err(bad(cmd, "`page` goes with `quick_link`")));
    }
    let doc = s.document_or(cmd)?;
    match page {
        Some(page) if doc.page(page).is_some() => Ok(Some(page)),
        Some(page) => Err(bad(cmd, format!("there is no page {page}"))),
        None => doc.first_foreground_page().map(|first| Some(first.id)).ok_or_else(|| bad(cmd, "the document has no pages")),
    }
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

fn preview(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.preview";
    let request = file_request(p, ID)?;
    let name = optional_text(p, "name", ID)?;
    let count = optional_whole(p, "count", ID)?.map_or(PREVIEW_ROWS, |n| usize::try_from(n).unwrap_or(usize::MAX)).min(MAX_DATA_ROWS);
    let file = data_import::load(&request).map_err(|e| file_problem(ID, None, e))?;
    // A file the reader refuses is an answer, with the tables it could list.
    let refusal = |source: Option<&diacraft_data::Source>, words: String| json!({"kind": request.kind.word(), "path": file.path, "choices": source.map(choices_answer).unwrap_or_default(), "refusal": words});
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
    let name = s.document_or(ID)?.data_sets.free_name(&wanted);
    let columns: Vec<Value> = read
        .headings
        .iter()
        .zip(&read.types)
        .enumerate()
        .map(|(at, (heading, &ty))| {
            let kept = read.kept_columns.iter().position(|&k| k == at);
            let field_name = kept.and_then(|place| read.field_names.get(place));
            json!({"heading": heading, "field_name": field_name, "type": data_import::model_type(ty).word(), "kept": kept.is_some()})
        })
        .collect();
    let rows = preview_rows(&read, count);
    let key = match read.key_headings() {
        columns if columns.is_empty() => json!({"by": "row_order"}),
        columns => json!({"by": "columns", "columns": columns}),
    };
    Ok(json!({
        "kind": request.kind.word(),
        "path": file.path,
        "name": name,
        "choices": choices_answer(&source),
        "selection": read.selection,
        "named_range": read.named_range,
        "headers": request.headers,
        "delimiter": source.delimiter().map(String::from),
        "encoding": source.encoding().map(Encoding::name),
        "encoding_label": source.encoding().map(Encoding::label),
        "columns": columns,
        "rows": rows,
        "row_count": read.rows.len(),
        "column_count": read.headings.len(),
        "key": key,
        "blank_formulas": read.blank_formulas,
        "notes": notes(read.blank_formulas),
        "refusal": Value::Null,
    }))
}

// ------------------------------------------------------------------------------------------------------------ data.set

fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.set";
    let id = required_u32(p, "set", ID)?;
    let rename = optional_text(p, "rename", ID)?;
    let remove = optional_bool(p, "remove", ID)?;
    let replace_links = optional_text(p, "replace_links", ID)?;
    let given = usize::from(rename.is_some()) + usize::from(remove == Some(true)) + usize::from(replace_links.is_some());
    if given != 1 {
        return Err(bad(ID, "give one of `rename`, `remove` (true) and `replace_links`"));
    }
    if remove == Some(true) {
        let answer = s.edit(REMOVE_STEP, |doc| remove_set(doc, id, ID))?;
        return Ok(json!({"changed": true, "removed": id, "sets": [answer]}));
    }
    let changed = match (rename, replace_links) {
        (Some(name), _) => s.edit_if(RENAME_STEP, |doc| {
            data_set(&doc.data_sets, id, ID)?;
            let changed = Arc::make_mut(&mut doc.data_sets).rename(id, name).map_err(|e| refused(ID, &e))?;
            Ok((changed, changed))
        })?,
        (None, Some(word)) => {
            let rule = LinkReplace::from_word(word).ok_or_else(|| bad(ID, "`replace_links` must be never, always or prompt"))?;
            s.edit_if(REPLACE_RULE_STEP, |doc| {
                if data_set(&doc.data_sets, id, ID)?.settings().replace_links == rule {
                    return Ok((false, false));
                }
                let set = Arc::make_mut(&mut doc.data_sets).get_mut(id).ok_or_else(|| no_set(ID, id))?;
                set.settings_mut().replace_links = rule;
                Ok((true, true))
            })?
        }
        (None, None) => false,
    };
    changed_answer(s, id, changed, ID)
}

/// `{changed, sets}` with the data set `id` as it is now.
fn changed_answer(s: &Session, id: u32, changed: bool, cmd: &str) -> Result<Value> {
    let doc = s.document_or(cmd)?;
    let set = data_set(&doc.data_sets, id, cmd)?;
    Ok(json!({"changed": changed, "sets": [set_answer(&doc.data_sets, set)]}))
}

/// Takes the data set out of `doc`, leaving its linked shapes their fields with `DataLinked` 0, and gives it as it was.
fn remove_set(doc: &mut Document, id: u32, cmd: &str) -> Result<Value> {
    let answer = set_answer(&doc.data_sets, data_set(&doc.data_sets, id, cmd)?);
    let removed = Arc::make_mut(&mut doc.data_sets).remove(id).ok_or_else(|| no_set(cmd, id))?;
    let kept = Arc::clone(&doc.data_sets);
    let names: HashSet<&str> = removed.columns().iter().map(|c| &*c.field_name).collect();
    let labels: HashSet<&str> = removed.columns().iter().map(|c| &*c.display_name).collect();
    let mut pages: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for link in removed.links() {
        pages.entry(link.page).or_default().push(link.shape);
    }
    for (page, shapes) in pages {
        // A field is the set's by its row's name, or else by a label that is one of its headings and that no data set which still links the shape holds.
        let claimed = |shape: u32, name: &str, label: &str| {
            names.contains(name)
                || (labels.contains(label)
                    && !kept.iter().any(|other| {
                        other.row_of_shape(page, shape).is_some()
                            && other.columns().iter().any(|c| &*c.field_name == name || &*c.display_name == label)
                    }))
        };
        shapedata::unmark_linked(doc, page, &shapes, &claimed).map_err(|problem| problem.into_engine(cmd))?;
    }
    Ok(answer)
}

/// The window state `p` asks for, from the one the drawing holds.
fn wanted_window(sets: &DataSets, p: &Value, cmd: &str) -> Result<WindowState> {
    let mut window = sets.window().clone();
    let mut given = false;
    if let Some(value) = p.get("order").filter(|v| !v.is_null()) {
        given = true;
        let order = set_ids(value, cmd)?;
        let mut seen = HashSet::new();
        for &id in &order {
            data_set(sets, id, cmd)?;
            if !seen.insert(id) {
                return Err(bad(cmd, format!("`order` names data set {id} twice")));
            }
        }
        window.order = order;
    }
    if let Some(value) = p.get("active") {
        given = true;
        window.active = match value {
            Value::Null => None,
            _ => {
                let id = required_u32(p, "active", cmd)?;
                data_set(sets, id, cmd)?;
                Some(id)
            }
        };
    }
    if let Some(value) = p.get("sort").filter(|v| !v.is_null()) {
        given = true;
        let Value::Object(object) = value else { return Err(bad(cmd, "`sort` must be an object {set, column, ascending}")) };
        sort_window(sets, &mut window, object, value, cmd)?;
    }
    if let Some(on) = optional_bool(p, "refresh_on_open", cmd)? {
        given = true;
        window.refresh_on_open = on;
    }
    if !given {
        return Err(bad(cmd, "give `order`, `active`, `sort` or `refresh_on_open`"));
    }
    Ok(window)
}

/// The data set ids of `order`: an array of whole numbers, no longer than the drawing may hold data sets.
fn set_ids(value: &Value, cmd: &str) -> Result<Vec<u32>> {
    let wrong = || bad(cmd, format!("`order` must be an array of at most {MAX_DATA_SETS} data set ids"));
    let Value::Array(items) = value else { return Err(wrong()) };
    if items.len() > MAX_DATA_SETS {
        return Err(wrong());
    }
    items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)).collect()
}

/// Puts the sort `sort` (the object `object`) into `window`: a null column takes the data set's sort out.
fn sort_window(sets: &DataSets, window: &mut WindowState, object: &Map<String, Value>, sort: &Value, cmd: &str) -> Result<()> {
    if let Some(unknown) = object.keys().find(|k| !matches!(k.as_str(), "set" | "column" | "ascending")) {
        return Err(bad(cmd, format!("`sort` takes set, column and ascending, not `{}`", unknown.chars().take(64).collect::<String>())));
    }
    let id = required_u32(sort, "set", cmd)?;
    let set = data_set(sets, id, cmd)?;
    let column = match object.get("column") {
        Some(Value::Null) => None,
        _ => {
            let column = required_text(sort, "column", cmd)?;
            let column = set.column(column).ok_or_else(|| bad(cmd, format!("data set {id} has no column of that identity")))?;
            Some(Arc::clone(&column.identity))
        }
    };
    let ascending = optional_bool(sort, "ascending", cmd)?.unwrap_or(true);
    window.sorts.retain(|s| s.set != id && sets.get(s.set).is_some());
    if let Some(column) = column {
        window.sorts.push(Sort { set: id, column, ascending });
    }
    Ok(())
}

fn view(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.view";
    let changed = s.edit_view(ID, |doc| {
        let window = wanted_window(&doc.data_sets, p, ID)?;
        if window == *doc.data_sets.window() {
            return Ok((false, false));
        }
        Arc::make_mut(&mut doc.data_sets).set_window(window);
        Ok((true, true))
    })?;
    let doc = s.document_or(ID)?;
    let sets = &doc.data_sets;
    let sorts: Vec<Value> = sets.iter().filter_map(|set| sets.sort_of(set.id())).map(sort_answer).collect();
    Ok(
        json!({"changed": changed, "order": sets.tab_order(), "active": sets.active(), "sorts": sorts, "refresh_on_open": sets.window().refresh_on_open}),
    )
}
