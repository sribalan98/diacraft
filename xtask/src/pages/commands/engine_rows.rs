//! The rows of the engine's `cmd!` tables.

use super::defs::Defs;
use super::expr::{optional, strings, text_of};
use super::kind::Kind;
use super::row::Row;
use super::source_file::SourceFile;
use crate::pages::help::keys::{arguments, calls, code};

/// The longest command id.
const MAX_ID: usize = 96;

/// Every command of `files`. A table row this tool cannot read is an error that names its file and line.
pub(super) fn rows(files: &[SourceFile], defs: &Defs) -> Result<Vec<Row>, String> {
    let mut found = Vec::new();
    for file in files {
        for open in calls(&file.text, "cmd!") {
            let line = file.text.get(..open).map_or(0, |before| before.matches('\n').count()) + 1;
            found.push(row(file, defs, open).map_err(|e| format!("commands: {}:{line}: {e}", file.rel))?);
        }
    }
    Ok(found)
}

/// The command of the `cmd!` whose `(` is at `open`: `cmd!([query] "id", label, [menu…], shortcut, params, enabled, run)`.
fn row(file: &SourceFile, defs: &Defs, open: usize) -> Result<Row, String> {
    let parts = arguments(&file.text, open).ok_or("a `cmd!` that does not close")?;
    let [first, label, menu, shortcut, params, _enabled, _run] = parts.as_slice() else {
        return Err(format!("a `cmd!` of {} parts, not 7", parts.len()));
    };
    let first = code(first);
    let (id, kind) = match first.strip_prefix("query").filter(|rest| rest.starts_with(char::is_whitespace)) {
        Some(rest) => (rest, Kind::Query),
        None => (first, Kind::Edit),
    };
    let id = text_of(defs, &file.rel, id, &[], 0)?;
    check_id(&id)?;
    Ok(Row {
        label: text_of(defs, &file.rel, label, &[], 0)?,
        menu: strings(defs, &file.rel, menu)?,
        shortcut: optional(defs, &file.rel, shortcut)?,
        params: text_of(defs, &file.rel, params, &[], 0)?,
        kind: Some(kind),
        module: file.module.clone(),
        id,
    })
}

/// Fails on an id that is not the registry's dotted words.
pub(super) fn check_id(id: &str) -> Result<(), String> {
    let fine = !id.is_empty() && id.len() <= MAX_ID && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.');
    if fine { Ok(()) } else { Err(format!("`{}` is no command id", id.chars().take(MAX_ID).collect::<String>())) }
}
