//! The sample diagrams of File, New (project rule): drawings of DiaCraft's own, each a command script under
//! `samples/<id>.jsonl` that is built into the program and run into a new drawing when a person opens it. No binary file is committed, and a sample is never a
//! file that a save could overwrite.
//!
//! A script is JSON Lines. Its first line is the header, `{"sample": {"name": ..., "description": ..., "stencils": [...]}}`, and every other line is a step,
//! `{"command": ID, "params": {...}}`, the form of the command line's `--commands`. A script is read as untrusted input under the command line's caps
//! ([`MAX_STEPS`], [`MAX_BYTES`], [`MAX_LINE_BYTES`]): a step that names an unknown command, or one a sample may not run ([`refused`]), is refused in words
//! before any step runs. The steps run in a session of their own, so a script that fails leaves the drawing on view as it was.

use serde_json::{Map, Value, json};

use diacraft_doc::Document;

use crate::memory::Budget;
use crate::stencil::{self, Units};
use crate::{Session, find_command, shown};

/// Most steps in one script: the command line's most steps in one run.
pub const MAX_STEPS: usize = 100_000;

/// Most bytes of one script: the command line's most bytes of `--commands` text in one run.
pub const MAX_BYTES: usize = 64 * 1024 * 1024;

/// Most bytes of one line of a script: the command line's most bytes in one line of JSON Lines.
pub const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;

/// Most characters of a sample's name.
pub const MAX_NAME_CHARS: usize = 64;

/// Most characters of a sample's description.
pub const MAX_DESCRIPTION_CHARS: usize = 300;

/// Most stencils a script may name.
pub const MAX_STENCILS: usize = 16;

/// The built-in samples, in the order the gallery shows them.
pub static SAMPLES: [Sample; 5] = [
    Sample { id: "order_process", script: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/order_process.jsonl")) },
    Sample { id: "organization_chart", script: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/organization_chart.jsonl")) },
    Sample { id: "system_overview", script: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/system_overview.jsonl")) },
    Sample { id: "office_network", script: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/office_network.jsonl")) },
    Sample { id: "office_floor_plan", script: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/office_floor_plan.jsonl")) },
];

/// One built-in sample: its id and its script.
pub struct Sample {
    pub id: &'static str,
    pub script: &'static str,
}

/// What the first line of a script says of the sample.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub name: String,
    pub description: String,
    /// The ids of the stencils the drawing needs, built-in or bundled, which are the ones open when the sample is.
    pub stencils: Vec<&'static str>,
}

/// One command of a script.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub command: String,
    pub params: Value,
}

/// A script read and checked: nothing of it has run.
#[derive(Clone, Debug, PartialEq)]
pub struct Script {
    pub header: Header,
    pub steps: Vec<Step>,
}

/// The sample `id` names.
pub fn find(id: &str) -> Option<&'static Sample> {
    SAMPLES.iter().find(|sample| sample.id == id)
}

/// The `(command, params)` an entry of a command script stands for: `{"command": ID, "params": {...}}`, `id` standing for `command` as in the MCP server's
/// `command_batch`. The command line reads its `--commands` with this too.
pub fn command_step(value: Value) -> Result<(String, Value), String> {
    let Value::Object(mut entry) = value else {
        return Err("a step must be an object such as {\"command\": \"file.new\"}".to_owned());
    };
    let command = match (entry.remove("command"), entry.remove("id")) {
        (Some(Value::String(id)), None) | (None, Some(Value::String(id))) => id,
        (Some(_), Some(_)) => return Err("give `command` or `id`, not both".to_owned()),
        (None, None) => return Err("no `command`".to_owned()),
        _ => return Err("`command` must be text: a command id".to_owned()),
    };
    let params = match entry.remove("params") {
        None | Some(Value::Null) => Value::Object(Map::new()),
        Some(object @ Value::Object(_)) => object,
        Some(_) => return Err(format!("`params` of `{}` must be a JSON object", shown(&command, 64))),
    };
    if let Some(key) = entry.keys().next() {
        return Err(format!("unknown key `{}`: a step has `command` (or `id`) and `params`", shown(key, 64)));
    }
    Ok((command, params))
}

/// Whether a sample may not run `command` with `params`: a sample is a recipe for one new drawing, so it makes, opens, saves and reads no file (`file.*`, and any
/// `path`), nests no batch, undoes nothing and drives no window.
pub fn refused(command: &str, params: &Value) -> bool {
    command.starts_with("file.")
        || command.starts_with("window.")
        || command.starts_with("app.")
        || matches!(command, "command.batch" | "edit.undo" | "edit.redo")
        || params.get("path").is_some()
}

/// The first line of `text` that is not blank, with its number, if there is one.
fn first_line(text: &str) -> Option<(usize, &str)> {
    text.strip_prefix('\u{feff}').unwrap_or(text).lines().enumerate().find(|(_, line)| !line.trim().is_empty())
}

fn check_line(number: usize, line: &str) -> Result<(), String> {
    if line.len() > MAX_LINE_BYTES {
        return Err(format!("line {}: the line is longer than {} MiB", number + 1, MAX_LINE_BYTES / (1024 * 1024)));
    }
    Ok(())
}

fn words(value: Option<Value>, key: &str, most: usize) -> Result<String, String> {
    let Some(Value::String(text)) = value else { return Err(format!("the header's `{key}` must be text")) };
    if text.trim().is_empty() || text.chars().count() > most || text.chars().any(char::is_control) {
        return Err(format!("the header's `{key}` must be 1 to {most} characters of text with no control character"));
    }
    Ok(text)
}

/// The id of the stencil `id` names, built-in or bundled, as the program holds it.
fn stencil_id(id: &str) -> Option<&'static str> {
    stencil::builtin_stencil(id).map(|s| s.id).or_else(|| stencil::bundled_rows::find(id).map(|row| row.id))
}

fn header_of(line: &str) -> Result<Header, String> {
    let value: Value = serde_json::from_str(line).map_err(|e| format!("the header is not JSON: {}", shown(&e.to_string(), 200)))?;
    let wrong = || "the first line must be the header, {\"sample\": {\"name\": ..., \"description\": ..., \"stencils\": [...]}}".to_owned();
    let Value::Object(mut outer) = value else { return Err(wrong()) };
    let Some(Value::Object(mut header)) = outer.remove("sample") else { return Err(wrong()) };
    if !outer.is_empty() {
        return Err(wrong());
    }
    let name = words(header.remove("name"), "name", MAX_NAME_CHARS)?;
    let description = words(header.remove("description"), "description", MAX_DESCRIPTION_CHARS)?;
    let Some(Value::Array(listed)) = header.remove("stencils") else {
        return Err("the header's `stencils` must be an array of stencil ids".to_owned());
    };
    if listed.len() > MAX_STENCILS {
        return Err(format!("the header names more than {MAX_STENCILS} stencils"));
    }
    let stencils = listed
        .iter()
        .map(|entry| {
            let id = entry.as_str().ok_or_else(|| "the header's `stencils` must be an array of stencil ids".to_owned())?;
            stencil_id(id).ok_or_else(|| format!("the header names no stencil `{}`", shown(id, 64)))
        })
        .collect::<Result<Vec<_>, String>>()?;
    if let Some(key) = header.keys().next() {
        return Err(format!("the header has an unknown key `{}`", shown(key, 64)));
    }
    Ok(Header { name, description, stencils })
}

/// The header of `text` alone: what a list of the samples shows, with no step read.
pub fn header(text: &str) -> Result<Header, String> {
    let (number, line) = first_line(text).ok_or_else(|| "the script is empty".to_owned())?;
    check_line(number, line)?;
    header_of(line)
}

/// `text` read and checked whole: the header and every step. Nothing runs.
pub fn parse(text: &str) -> Result<Script, String> {
    if text.len() > MAX_BYTES {
        return Err(format!("the script is more than {} MiB", MAX_BYTES / (1024 * 1024)));
    }
    let header = header(text)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut steps = Vec::new();
    for (number, line) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()).skip(1) {
        if steps.len() >= MAX_STEPS {
            return Err(format!("the script has more than {MAX_STEPS} steps"));
        }
        check_line(number, line)?;
        let at = |e: String| format!("line {}: {e}", number + 1);
        let value: Value = serde_json::from_str(line).map_err(|e| at(shown(&e.to_string(), 200)))?;
        let (command, params) = command_step(value).map_err(at)?;
        if find_command(&command).is_none() {
            return Err(at(format!("unknown command `{}`", shown(&command, 64))));
        }
        if refused(&command, &params) {
            return Err(at(format!("a sample cannot run `{}`: it makes one new drawing and touches no file", shown(&command, 64))));
        }
        steps.push(Step { command, params });
    }
    Ok(Script { header, steps })
}

/// The drawing `script` makes, in the units `units`: a blank drawing of those units, then the steps in order, in a session of its own on `budget`. A step that
/// fails is named in the answer and no drawing is made.
pub fn build(budget: &Budget, script: &Script, units: Units) -> Result<Document, String> {
    let mut drawing = Session::with_budget(budget.clone());
    drawing.execute("file.new", &json!({ "units": units.word() })).map_err(|e| e.to_string())?;
    for (index, step) in script.steps.iter().enumerate() {
        drawing
            .execute(&step.command, &step.params)
            .map_err(|e| format!("step {} (`{}`) failed: {}", index + 1, shown(&step.command, 64), shown(&e.to_string(), 300)))?;
    }
    drawing.document().cloned().ok_or_else(|| "the script left no drawing".to_owned())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/template/sample/tests.rs"]
mod tests;
