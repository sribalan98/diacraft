//! The documents of a session: `document.list`, `document.activate` and `document.run`, and the checks that keep a master window to its own commands.

use serde_json::{Value, json};

use crate::cmd::{CommandSpec, always, has_document, required_text};
use crate::error::{EngineError, bad, shown};
use crate::session::{DocEntry, DocId, DocKind, PAGES_WORDS, SAVE_WORDS};
use crate::{Result, Session, find_command};

/// The commands that open, close, save or switch documents. `document.run` refuses them, so that no call switches documents inside another.
const NOT_INSIDE_A_RUN: &[&str] = &[
    "document.activate",
    "document.run",
    "file.new",
    "file.open",
    "master.edit",
    "master.close",
    "stencil.new",
    "stencil.open",
    "stencil.edit",
    "stencil.close",
    "stencil.save",
    "stencil.save_as",
];

/// What the commands that save the drawing say of a stencil.
const STENCIL_SAVE_WORDS: &str =
    "A stencil is saved with stencil.save, or with stencil.save_as to give it another file: file.save and file.save_as save the drawing.";

/// What the commands that change the drawing's pages say of a stencil.
const STENCIL_PAGES_WORDS: &str = "A stencil has no page to show: its masters are the stencil, and the master commands change them. Add, copy, move and delete pages in the drawing.";

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "document.list", "Documents", [], None, "none", always, list),
        cmd!(
            "document.activate",
            "Switch Windows",
            ["View", "Window"],
            None,
            "document: text, the id of the document to make the active one: drawing, or master:N for a master window (see document.list). \
             Every command then works on that document, and the drawing is as it was when it is made active again",
            has_document,
            activate
        ),
        cmd!(
            "document.run",
            "Run in Document",
            [],
            None,
            "document: text, the id of the document to run the command in. It is drawing, stencil:ID for a stencil open for editing, or master:N for a master window (see document.list); command: text, the id of the command to \
             run, which may not open, close, save or switch documents. Those are document.activate, document.run, file.new, file.open, master.edit, master.close and the stencil commands that open, close or save a stencil, which \
             name the stencil in their own params; params: object, optional, the command's own params. The step the command makes is recorded in that document's undo history, and the active document is the one it was before",
            has_document,
            run_in
        ),
    ]
}

/// `enabled` of the commands that add, copy, move or delete the drawing's pages: a master window has exactly one page.
pub(in crate::cmd) fn can_edit_pages(s: &Session) -> std::result::Result<(), String> {
    has_document(s)?;
    match s.active_kind() {
        DocKind::Drawing => Ok(()),
        DocKind::Stencil => Err(STENCIL_PAGES_WORDS.to_owned()),
        DocKind::Master => Err(PAGES_WORDS.to_owned()),
    }
}

/// `enabled` of the commands that save the drawing: a master window is saved with its drawing, and a stencil has commands of its own.
pub(in crate::cmd) fn can_save_drawing(s: &Session) -> std::result::Result<(), String> {
    has_document(s)?;
    match s.active_kind() {
        DocKind::Drawing => Ok(()),
        DocKind::Stencil => Err(STENCIL_SAVE_WORDS.to_owned()),
        DocKind::Master => Err(SAVE_WORDS.to_owned()),
    }
}

/// `enabled` of the commands that replace the drawing (`file.new`, `file.open`): not while a master window of it is open.
pub(in crate::cmd) fn can_replace_drawing(s: &Session) -> std::result::Result<(), String> {
    s.replace_refusal().map_or(Ok(()), |words| Err(words.to_owned()))
}

/// The document `p` names in `document`, or the words that say why it names none.
fn document_param(p: &Value, cmd: &str) -> Result<DocId> {
    DocId::parse(required_text(p, "document", cmd)?).map_err(|why| bad(cmd, why))
}

/// Lists the documents of the session → `{active, documents}`, each `{id, kind, title, active, unsaved}` and, for a master window, `owner` (the id of the document it belongs to) and `master` (the
/// master's `ID`). The drawing is first. With no drawing open there is none (`active` is null).
fn list(s: &mut Session, _: &Value) -> Result<Value> {
    let entries = s.document_entries();
    let active = entries.iter().find(|entry| entry.active).map(|entry| entry.id.to_string());
    let documents: Vec<Value> = entries.iter().map(entry_json).collect();
    Ok(json!({ "active": active, "documents": documents }))
}

fn entry_json(entry: &DocEntry) -> Value {
    let mut value =
        json!({ "id": entry.id.to_string(), "kind": entry.id.kind().word(), "title": entry.title, "active": entry.active, "unsaved": entry.unsaved });
    if let Value::Object(map) = &mut value {
        if let Some(owner) = &entry.owner {
            map.insert("owner".to_owned(), json!(owner.to_string()));
        }
        if let Some(master) = entry.master {
            map.insert("master".to_owned(), json!(master));
        }
    }
    value
}

/// Makes a document the active one → `{document, switched}`. The revision moves, so a window draws it. A switch is no undo step and changes no document, and it is refused inside a batch. A
/// stencil is never the active document: it has no page to show.
fn activate(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document.activate";
    let target = document_param(p, ID)?;
    let switched = s.activate(ID, &target)?;
    Ok(json!({ "document": target.to_string(), "switched": switched }))
}

/// Runs a command in a document → `{document, command, result}`, `result` being the command's own answer. The document is the active one for the length of the call and the earlier active
/// document is active again at its end, a command that fails included. The command's undo step is recorded in the document it ran in. A command that journals is journaled as this call.
fn run_in(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "document.run";
    let target = document_param(p, ID)?;
    let command = required_text(p, "command", ID)?;
    if NOT_INSIDE_A_RUN.contains(&command) {
        return Err(bad(
            ID,
            format!("`{}` opens, closes, saves or switches documents, so it cannot run inside a document.run call.", shown(command)),
        ));
    }
    let spec = find_command(command).ok_or_else(|| EngineError::UnknownCommand(shown(command)))?;
    let none = Value::Null;
    let inner = p.get("params").unwrap_or(&none);
    let result = s.in_document(ID, &target, |s| s.run_spec(spec, inner))?;
    if !spec.journal {
        s.leave_unjournaled();
    }
    Ok(json!({ "document": target.to_string(), "command": command, "result": result }))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/documents/tests.rs"]
mod tests;
