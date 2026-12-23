//! The rows of the window's `UI_COMMANDS` table.

use super::defs::Defs;
use super::engine_rows::check_id;
use super::expr::{optional, strings, text_of};
use super::row::Row;
use super::source_file::SourceFile;
use crate::pages::help::keys::{array, closing, code, split};

/// The fields of a `UiCommand`, in the order the struct declares them.
const FIELDS: [&str; 5] = ["id", "label", "menu", "shortcut", "params"];

/// Every command of the table. Each entry of the array must be a `UiCommand { … }` with exactly the fields of [`FIELDS`], after comments and `cfg` attributes. A
/// command of the desktop or the browser build alone has its row; a command of a test build alone has none.
pub(super) fn rows(file: &SourceFile, defs: &Defs) -> Result<Vec<Row>, String> {
    let body = array(&file.text, "UI_COMMANDS").ok_or_else(|| format!("commands: {}: no `UI_COMMANDS` array", file.rel))?;
    let mut found = Vec::new();
    for entry in split(body) {
        let shown: String = code(entry).chars().take(60).collect();
        let named = |e| format!("commands: {}: {e} (at `{shown}`)", file.rel);
        if let Some(entry) = built(entry).map_err(named)? {
            found.push(row(file, defs, entry).map_err(named)?);
        }
    }
    Ok(found)
}

/// `entry` without the attributes before it; `None` for an entry of a test build alone. An attribute other than `cfg` is an error.
fn built(entry: &str) -> Result<Option<&str>, String> {
    let mut rest = code(entry);
    let mut test_only = false;
    while rest.starts_with("#[") {
        let close = closing(rest, 1).ok_or("an attribute that does not close")?;
        let attribute = rest.get(2..close).unwrap_or_default();
        if !attribute.starts_with("cfg(") {
            return Err(format!("`#[{attribute}]` is not an attribute this tool knows"));
        }
        test_only |= attribute == "cfg(test)";
        rest = code(rest.get(close + 1..).unwrap_or_default());
    }
    Ok((!test_only).then_some(rest))
}

fn row(file: &SourceFile, defs: &Defs, entry: &str) -> Result<Row, String> {
    let inner = entry.strip_prefix("UiCommand").map(str::trim_start).and_then(|e| e.strip_prefix('{')).and_then(|e| e.strip_suffix('}'));
    let inner = inner.ok_or("an entry of `UI_COMMANDS` that is not a `UiCommand { … }`")?;
    let mut values: [Option<&str>; 5] = [None; 5];
    for field in split(inner) {
        let (name, value) = code(field).split_once(':').ok_or("a field without a value")?;
        let slot = FIELDS.iter().position(|f| *f == name.trim()).and_then(|at| values.get_mut(at));
        let slot = slot.ok_or_else(|| format!("`{}` is no field this tool knows", name.trim()))?;
        if slot.replace(value).is_some() {
            return Err(format!("`{}` is set twice", name.trim()));
        }
    }
    let [Some(id), Some(label), Some(menu), Some(shortcut), Some(params)] = values else {
        return Err("a `UiCommand` without all of id, label, menu, shortcut and params".to_owned());
    };
    let id = text_of(defs, &file.rel, id, &[], 0)?;
    check_id(&id)?;
    Ok(Row {
        label: text_of(defs, &file.rel, label, &[], 0)?,
        menu: strings(defs, &file.rel, menu)?,
        shortcut: optional(defs, &file.rel, shortcut)?,
        params: text_of(defs, &file.rel, params, &[], 0)?,
        kind: None,
        module: String::new(),
        id,
    })
}
