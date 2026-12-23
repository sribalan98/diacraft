//! (`docs/commands/page.md`):
//! **a command that changes the drawing refuses a shape it names by its `ID` that is on a locked
//! layer**, in words that name the layer, and changes nothing. The registry asks it of every journaled command before it runs ([`refuse`], from
//! `Session::check`), so a command added later cannot skip it.
//!
//! The shapes named are the `ids` and the `id` (but not for [`ID_NAMES_NO_SHAPE`]), and the `container`, `lane`, `phase`, `shapes`, `group`,
//! `into_group`, `continue` and `list`. A connector's ends and the shape a callout is tied to (`target` of `callout.attach`) are left to the layers' Glue box (
//! `draw::layers::glue_refusal`). A call that only reads ([`READ_UNLESS_GIVEN`]), the commands of [`PASSES_OVER_LOCKED`] and the writes
//! of `sheet.set_cells` have rules of their own. Each shape goes by its own `LayerMember` ([`crate::draw::layers::first_locked`]) on the page
//! the commands themselves work on (`page_for`). A drawing with no locked layer costs the read of each page's table and no walk of any page.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::Session;
use crate::cmd::CommandSpec;
use crate::draw::{self, layers};
use crate::error::{Result, bad};

/// The commands whose `id` names no shape: a page's (`page.*`), a style's (`style.rename`), a master's (`master.alt_text`), a stencil's (`stencil.*`) or a help topic's (`help.topic`). Their `ids`, if they had any, would be shapes.
pub(crate) const ID_NAMES_NO_SHAPE: &[&str] =
    &["page.rename", "page.duplicate", "page.delete", "page.move", "style.rename", "master.alt_text", "stencil.open", "stencil.close", "help.topic"];

/// The commands that pass over a shape on a locked layer themselves (they change the others, name it in their answer's `skipped`, and are refused in the words of the lock when
/// every shape they name is on one), so the registry does not refuse them for it.
pub(crate) const PASSES_OVER_LOCKED: &[&str] = &["hyperlink.add", "shape.convert_to_group", "shape.update_alignment_box"];

/// The commands that read, set and clear in one call, each with the keys that make a call a write: a call that gives none of them only reads, and a read changes nothing, so it is no
/// edit of the shape it names (the alt text of a shape on a locked layer can be read: the window reads it, and so must a program). A key is given when the call has it and it is
/// neither `null` nor `false` (`clear: false` clears nothing; a text that is `false` is no text, which the command refuses in its own words).
pub(crate) const READ_UNLESS_GIVEN: &[(&str, &[&str])] = &[("shape.alt_text", &["title", "description", "clear"])];

/// Whether `spec` run with `p` is a call of a command of [`READ_UNLESS_GIVEN`] that gives nothing to write.
fn only_reads(spec: &CommandSpec, p: &Value) -> bool {
    let gives = |key: &&str| !matches!(p.get(*key), None | Some(Value::Null) | Some(Value::Bool(false)));
    READ_UNLESS_GIVEN.iter().any(|(id, keys)| *id == spec.id && !keys.iter().any(gives))
}

/// The shapes `p` names by `ID`, for the command `spec`: the whole numbers of its `ids`, at most `MAX_IDS` of them, and its `id`. What is not a whole number
/// is left for the command to refuse.
fn named_shapes(spec: &CommandSpec, p: &Value) -> Vec<u32> {
    let whole = |v: &Value| v.as_u64().and_then(|n| u32::try_from(n).ok());
    let mut ids: Vec<u32> = match p.get("ids") {
        Some(Value::Array(items)) => items.iter().take(crate::cmd::params::MAX_IDS).filter_map(whole).collect(),
        _ => Vec::new(),
    };
    // A `sheet.*` call with a `master` names a shape of that master, which no page's layer locks.
    let master_shape = spec.id.starts_with("sheet.") && p.get("master").is_some_and(|m| !m.is_null());
    if !ID_NAMES_NO_SHAPE.contains(&spec.id)
        && !master_shape
        && let Some(id) = p.get("id").and_then(whole)
    {
        ids.push(id);
    }
    // The container a container command names is changed too: its list of members and its box.
    if spec.id.starts_with("container.")
        && let Some(container) = p.get("container").and_then(whole)
    {
        ids.push(container);
    }
    // The shapes a data command links, unlinks or matches are changed: their fields are written.
    if matches!(spec.id, "data.link" | "data.unlink" | "data.autolink")
        && let Some(Value::Array(items)) = p.get("shapes")
    {
        ids.extend(items.iter().take(crate::cmd::params::MAX_IDS).filter_map(whole));
    }
    // The group `shape.add_to_group` names is changed too: its members and its box.
    if spec.id == "shape.add_to_group"
        && let Some(group) = p.get("group").and_then(whole)
    {
        ids.push(group);
    }
    // The group a dropped, moved or copied shape is let go into is changed too: its members and its box.
    if let Some(group) = p.get("into_group").and_then(whole) {
        ids.push(group);
    }
    // The list a `list.*` command names is changed too: its order.
    if let Some(list) = p.get("list").and_then(whole) {
        ids.push(list);
    }
    // The line `shape.draw` goes on from is changed too: its geometry rows and its box.
    if let Some(id) = p.get("continue").and_then(whole) {
        ids.push(id);
    }
    // The lane or phase a `swimlane.*` command names is changed too: its place in the list and its box, and what it holds.
    if spec.id.starts_with("swimlane.") {
        for key in ["lane", "phase"] {
            if let Some(id) = p.get(key).and_then(whole) {
                ids.push(id);
            }
        }
    }
    ids
}

/// The shapes of pages that the writes of a `sheet.set_cells` call name, each with the page it names them on: a write names its own sheet when it names any, else the call's
/// (`sheet_keys_of`), and one that names a master's shape, a page's own sheet, a style or the document names no shape of a page. At most [`crate::cmd::sheet::MAX_WRITE_ITEMS`]
/// writes are read: the command refuses a call with more.
fn written_shapes(p: &Value) -> Vec<(Option<u32>, Vec<u32>)> {
    let Some(Value::Array(items)) = p.get("writes") else { return Vec::new() };
    let whole = |v: &Value| v.as_u64().and_then(|n| u32::try_from(n).ok());
    let mut by_page: BTreeMap<Option<u32>, Vec<u32>> = BTreeMap::new();
    for item in items.iter().take(crate::cmd::sheet::MAX_WRITE_ITEMS) {
        let Value::Object(write) = item else { continue };
        let keys = crate::cmd::sheet::sheet_keys_of(p, write);
        if keys.get("master").is_some_and(|m| !m.is_null()) {
            continue;
        }
        let Some(id) = keys.get("id").and_then(whole) else { continue };
        let page = match keys.get("page") {
            None | Some(Value::Null) => None,
            Some(v) => match whole(v) {
                Some(page) => Some(page),
                // The command refuses a page that is no whole number in its own words.
                None => continue,
            },
        };
        by_page.entry(page).or_default().push(id);
    }
    by_page.into_iter().collect()
}

/// Whether one of `ids`, named on page `named` (else on the first page that holds them all), is on a locked layer.
fn refuse_group(s: &Session, spec: &CommandSpec, named: Option<u32>, ids: &[u32]) -> Result<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let Some(doc) = s.document() else { return Ok(()) };
    // No page of the drawing locks a layer: nothing to look for, and no walk.
    let locks = |page: u32| layers::has_locked_layer(doc, page);
    if !named.map_or_else(|| doc.pages.iter().any(|pg| locks(pg.id)), locks) {
        return Ok(());
    }
    let Some(page) = draw::page_holding(doc, named, ids) else { return Ok(()) };
    match layers::first_locked(doc, page, ids).map_err(|e| e.into_engine(spec.id))? {
        Some((id, layer)) => Err(bad(spec.id, layers::locked_words(id, &layer))),
        None => Ok(()),
    }
}

/// Refuses `spec` run with `p` when it changes the drawing and names a shape that is on a locked layer: a bad-parameters error whose words name the shape
/// and the layer. Anything else passes: a query, a call that only reads ([`READ_UNLESS_GIVEN`]), a command that names no shape, no document, a page that is not there.
pub(crate) fn refuse(s: &Session, spec: &CommandSpec, p: &Value) -> Result<()> {
    if !spec.journal || only_reads(spec, p) || PASSES_OVER_LOCKED.contains(&spec.id) {
        return Ok(());
    }
    let ids = named_shapes(spec, p);
    if !ids.is_empty() {
        let named = match p.get("page") {
            None | Some(Value::Null) => Some(None),
            // The command refuses a page that is no whole number in its own words: skip only the call-level group check, so the writes of a batch are still checked.
            Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some),
        };
        if let Some(named) = named {
            refuse_group(s, spec, named, &ids)?;
        }
    }
    // The writes of a batch of sheet writes each name a shape of their own: one on a locked layer refuses the whole call.
    if spec.id == "sheet.set_cells" {
        for (named, ids) in written_shapes(p) {
            refuse_group(s, spec, named, &ids)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/shape/locked/tests.rs"]
mod tests;
