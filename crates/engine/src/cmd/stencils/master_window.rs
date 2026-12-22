//! `master.edit`, `master.close`, `master.properties` and `master.parts`: the master drawing window (to **-6**, **-9**, **-11**).
//!
//! `master.edit` opens a master of the drawing, or of a stencil open for editing, in a window of its own and makes the window the active document; a master that is open in a
//! window already is made active and no second window is made. **And -5.** `master.close` closes a window: with `update` true the window's page sheet, shapes and connects go into the
//! master in one undo step of the master's owner named Edit Master (the instances follow, in the same step), with `update` false the changes are dropped, and with `update` left out the call is
//! refused. `master.properties` writes a master's name, prompt, search words and the other attributes of its row. `master.parts` lists the shapes of the active window as a tree.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Master, Value as CellValue};
use serde_json::{Value, json};

use crate::cmd::masters::{self, Target};
use crate::cmd::params::{optional_bool, optional_whole};
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::error::{Result, bad, failed};
use crate::master_window::{self, Done, WINDOW_PAGE};
use crate::session::{DocId, DocKind, SideKind, SideSpec, State};
use crate::stencil::document_stencil;
use crate::{Session, undo_label};

/// The most characters of a master's prompt.
const MAX_PROMPT_CHARS: usize = 512;

/// The most characters of a master's search words.
const MAX_KEYWORD_CHARS: usize = 1_000;

/// The largest number `IconSize` takes (1 normal, 2 tall, 3 wide and 4 double).
const MAX_ICON_SIZE: u32 = 4;

/// The largest number `AlignName` takes (1 left, 2 centre and 3 right).
const MAX_ALIGN_NAME: u32 = 3;

// ------------------------------------------------------------------------------------------------------------------------------ properties

/// What a `master.properties` or a `master.new` call gives a master.
pub(in crate::cmd) struct Change {
    pub(in crate::cmd) name: Option<String>,
    prompt: Option<String>,
    keywords: Option<String>,
    icon_size: Option<u32>,
    align_name: Option<u32>,
    match_by_name: Option<bool>,
}

impl Change {
    /// What the call `cmd` gives: with `needs_one` the call is refused when it gives nothing (`master.properties`), and without it nothing is a change that does nothing (`master.new`).
    pub(in crate::cmd) fn read(p: &Value, cmd: &str, needs_one: bool) -> Result<Change> {
        let name = optional_text(p, "name", cmd)?.map(str::to_owned);
        if let Some(name) = &name {
            masters::check_name(name).map_err(|rule| bad(cmd, rule))?;
        }
        let change = Change {
            name,
            prompt: plain_text(p, "prompt", MAX_PROMPT_CHARS, cmd)?,
            keywords: plain_text(p, "keywords", MAX_KEYWORD_CHARS, cmd)?,
            icon_size: small_number(p, "icon_size", MAX_ICON_SIZE, cmd)?,
            align_name: small_number(p, "align_name", MAX_ALIGN_NAME, cmd)?,
            match_by_name: optional_bool(p, "match_by_name", cmd)?,
        };
        let any = change.name.is_some()
            || change.prompt.is_some()
            || change.keywords.is_some()
            || change.icon_size.is_some()
            || change.align_name.is_some()
            || change.match_by_name.is_some();
        if any || !needs_one {
            Ok(change)
        } else {
            Err(bad(cmd, "Give at least one of name, prompt, keywords, icon_size, align_name and match_by_name."))
        }
    }

    /// Writes the change into `master`, whose name `universal` says what to do with `NameU` for. → whether anything changed.
    pub(in crate::cmd) fn write(&self, master: &mut Master, universal: &masters::Universal) -> Result<bool> {
        let was = (master.name.clone(), master.name_u.clone(), master.raw.clone(), Arc::clone(&master.sheet));
        if let Some(name) = &self.name {
            masters::write_name(master, name, universal);
        }
        let attributes = [
            ("Prompt", self.prompt.clone()),
            ("IconSize", self.icon_size.map(|n| n.to_string())),
            ("AlignName", self.align_name.map(|n| n.to_string())),
            ("MatchByName", self.match_by_name.map(|on| String::from(if on { "1" } else { "0" }))),
        ];
        for (attribute, value) in &attributes {
            if let Some(value) = value {
                masters::set_raw(&mut master.raw, attribute, value);
            }
        }
        if let Some(words) = &self.keywords {
            write_keywords(master, words)?;
        }
        Ok(was != (master.name.clone(), master.name_u.clone(), master.raw.clone(), Arc::clone(&master.sheet)))
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "master.edit",
            "Edit Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil whose master is edited. It is `document` or left out for the drawing's own masters (the Document Stencil). It may also be a stencil open for editing (stencil.new, stencil.edit), and no other stencil; \
             master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master. \
             Opens the master in a master window, a document of its own with the master's shapes on one page, and makes it the active document (see document.list). A master that is open in a window already is made active and no second window is made, and at most 8 windows are open at once. \
             The window is closed with master.close, which says whether the changes go into the master",
            has_document,
            edit
        ),
        cmd!(
            "master.close",
            "Close Master Window",
            [],
            None,
            "update: true or false, which the call must give. With true the page sheet, shapes and connection points of the window go into the master and the shapes that use it are updated, in one undo step of the master's document \
             named Edit Master. With false the window's changes are dropped and nothing changes. An update that would reach more than 100000 shapes that use the master or change more than 1000000 of their members is refused, and so \
             is one for a master that has gone. Nothing is then changed and the window stays open; document: text, optional, the id of the window to close (master:N, see document.list), the active master window when left out",
            has_document,
            close
        ),
        cmd!(
            "master.properties",
            "Master Properties",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil whose master is changed, as master.rename takes it; master: the master's id (a whole number or its text) or its name; \
             name: text, optional. The name it takes, written as master.rename writes it; \
             prompt: text, optional. At most 512 characters with no control character, the tile's tooltip; \
             keywords: text, optional, at most 1000 characters with no control character. They are the words a shape search finds the master by (its ShapeKeywords cell), an empty text for none; \
             icon_size: whole number from 0 to 4, optional. The size of the master's icon as the file keeps it: 1 normal, 2 tall, 3 wide, 4 double; \
             align_name: whole number from 0 to 3, optional. Where the master's name stands under its icon as the file keeps it: 1 left, 2 centre, 3 right; \
             match_by_name: true or false, optional, whether a shape is matched to the master by name. \
             At least one of them is given. One undo step named Master Properties. A master that is open in a master window is refused, as an update would write its page sheet over the changes",
            has_document,
            properties
        ),
        cmd!(
            query "master.parts",
            "Master Parts",
            [],
            None,
            "none",
            has_document,
            parts
        ),
    ]
}

// ---------------------------------------------------------------------------------------------------------------------------------------- edit

/// The title of the document `owner`, for the title of a window of one of its masters.
fn owner_title(s: &Session, owner: &DocId) -> String {
    match owner {
        DocId::Drawing => document_stencil::TITLE.to_owned(),
        other => s.document_entries().into_iter().find(|entry| &entry.id == other).and_then(|entry| entry.title).unwrap_or_else(|| other.to_string()),
    }
}

/// Opens the master at `at` of the document `owner`, which holds `doc`, in a window of its own, parked.
fn open_window(s: &mut Session, owner: &DocId, doc: &Document, at: usize) -> Result<DocId> {
    const ID: &str = "master.edit";
    let master = doc.masters.get(at).ok_or_else(|| failed(ID, "the master is no longer there"))?;
    let window = master_window::window_document(doc, at).map_err(|problem| problem.into_engine(ID))?;
    let highest = crate::draw::page_stats(&window, WINDOW_PAGE).map_or(0, |(highest, _)| highest);
    let title = format!("{} ({})", master_window::title_of(master), owner_title(s, owner));
    let state = State::fresh(Arc::new(window)).with_ids_above(WINDOW_PAGE, highest);
    s.add_side(ID, SideSpec { kind: SideKind::Master { owner: owner.clone(), master: master.id }, title, state })
}

/// Opens a master in a window and makes the window active → `{document, owner, master, name, already_open, switched}`.
fn edit(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.edit";
    let key = crate::cmd::stencils::master_key(p, ID)?;
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let owner = target.owner();
    let doc = s.document_of(&owner).ok_or_else(|| failed(ID, "no document open"))?;
    let at = masters::position(&document_stencil::opened(&doc), &key, ID, &target)?;
    let master = doc.masters.get(at).ok_or_else(|| failed(ID, "the master is no longer there"))?;
    let (master_id, name) = (master.id, masters::named(master));
    let (window, already_open) = match s.master_window_of(&owner, master_id) {
        Some(open) => (open, true),
        None => (open_window(s, &owner, &doc, at)?, false),
    };
    let switched = match s.activate(ID, &window) {
        Ok(switched) => switched,
        Err(refused) => {
            if !already_open {
                // A window that was made for this call and cannot be shown is not left behind.
                s.side_take(ID, &window)?;
            }
            return Err(refused);
        }
    };
    Ok(
        json!({ "document": window.to_string(), "owner": owner.to_string(), "master": master_id, "name": name, "already_open": already_open, "switched": switched }),
    )
}

// --------------------------------------------------------------------------------------------------------------------------------------- close

/// The window a `master.close` names, with its owner and master: the `document` param, else the active document, which must be a master window.
fn window_of(s: &Session, p: &Value) -> Result<(DocId, DocId, u32)> {
    const ID: &str = "master.close";
    let window = match optional_text(p, "document", ID)? {
        Some(text) => DocId::parse(text).map_err(|why| bad(ID, why))?,
        None => s.active_document().clone(),
    };
    let info = s.side_info(&window).filter(|_| window.kind() == DocKind::Master);
    match info.and_then(|info| info.owner.zip(info.master)) {
        Some((owner, master)) => Ok((window, owner, master)),
        None => Err(failed(ID, "No master window is open there: master.edit opens one, and document.list says which are open.")),
    }
}

/// Writes the window `window` of the master `master` of `owner` into the master, in one undo step of `owner` named Edit Master, and refreshes what uses it.
fn update_owner(s: &mut Session, window: &DocId, owner: &DocId, master: u32) -> Result<Done> {
    const ID: &str = "master.close";
    let window_doc = s.document_of(window).ok_or_else(|| failed(ID, "the window is no longer open"))?;
    s.in_document(ID, owner, |s| {
        let caps = s.master_update_caps();
        let update = {
            let doc = s.document_or(ID)?;
            let ids = |page: u32| {
                let (highest, count) = s.page_stats(page).unwrap_or((0, 0));
                (highest.max(s.id_floor(page)), count)
            };
            master_window::plan(doc, &window_doc, master, &caps, &ids).map_err(|problem| problem.into_engine(ID))?
        };
        let done = s.edit_if(undo_label::EDIT_MASTER, |doc| {
            let done = master_window::apply(doc, update).map_err(|problem| problem.into_engine(ID))?;
            let changed = done.changed;
            Ok((done, changed))
        })?;
        for (page, id) in &done.highest {
            s.note_id(*page, *id);
        }
        Ok(done)
    })
}

/// Closes a master window → `{document, owner, master, updated}` and, for an update, `{changed, instances, updated_instances, members_added, members_removed, ends_on_whole_shape, ends_unglued}`.
fn close(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.close";
    let update = optional_bool(p, "update", ID)?.ok_or_else(|| {
        bad(ID, "`update` is needed: true puts the changes of the window into the master and the shapes that use it, false drops them")
    })?;
    let (window, owner, master) = window_of(s, p)?;
    let done = if update { Some(update_owner(s, &window, &owner, master)?) } else { None };
    s.side_take(ID, &window)?;
    let mut answer = json!({ "document": window.to_string(), "owner": owner.to_string(), "master": master, "updated": update });
    if let (Some(done), Value::Object(map)) = (done, &mut answer) {
        map.insert("changed".to_owned(), json!(done.changed));
        map.insert("instances".to_owned(), json!(done.instances));
        map.insert("updated_instances".to_owned(), json!(done.updated));
        map.insert("members_added".to_owned(), json!(done.added));
        map.insert("members_removed".to_owned(), json!(done.removed));
        map.insert("ends_on_whole_shape".to_owned(), json!(done.reglued));
        map.insert("ends_unglued".to_owned(), json!(done.unglued));
        if !done.unreadable.is_empty() {
            map.insert("connection_points_not_followed".to_owned(), json!(done.unreadable));
        }
    }
    Ok(answer)
}

/// The text `p` gives for `key` with no control character and no more than `most` characters, if it gives one.
fn plain_text(p: &Value, key: &str, most: usize, cmd: &str) -> Result<Option<String>> {
    let Some(text) = optional_text(p, key, cmd)? else { return Ok(None) };
    if text.chars().count() > most || text.chars().any(char::is_control) {
        return Err(bad(cmd, format!("`{key}` is at most {most} characters with no control character")));
    }
    Ok(Some(text.to_owned()))
}

/// The whole number `p` gives for `key`, no more than `most`, if it gives one.
fn small_number(p: &Value, key: &str, most: u32, cmd: &str) -> Result<Option<u32>> {
    let number = optional_whole(p, key, cmd)?;
    match number {
        Some(n) if n > most => Err(bad(cmd, format!("`{key}` is a whole number from 0 to {most}"))),
        _ => Ok(number),
    }
}

/// Gives the master's page sheet the search words `words` in its `ShapeKeywords` cell, and leaves the sheet alone when it holds them.
fn write_keywords(master: &mut Master, words: &str) -> Result<()> {
    const ID: &str = "master.properties";
    let held = master.sheet.cell("ShapeKeywords").and_then(|cell| cell.value.as_ref()).map(CellValue::text);
    if held == Some(words) || (held.is_none() && words.is_empty()) {
        return Ok(());
    }
    let cell = Cell { value: Some(CellValue::from_text(words)), ..Cell::default() };
    Arc::make_mut(&mut master.sheet)
        .set_cell(&CellAddr::direct("ShapeKeywords"), cell)
        .map_err(|why| failed(ID, format!("the search words cannot be written: {why}")))?;
    Ok(())
}

/// Changes a master's attributes → `{stencil, master, name, changed}`.
fn properties(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.properties";
    let key = crate::cmd::stencils::master_key(p, ID)?;
    let change = Change::read(p, ID, true)?;
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    s.in_document(ID, &target.owner(), |s| properties_in_active(s, &key, &change, &target))
}

/// Changes the master in the active document, the drawing or a stencil open for editing.
fn properties_in_active(s: &mut Session, key: &str, change: &Change, target: &Target) -> Result<Value> {
    const ID: &str = "master.properties";
    let doc = s.document_or(ID)?;
    let at = masters::position(&document_stencil::opened(doc), key, ID, target)?;
    masters::refuse_if_open(s, doc, at, target, ID)?;
    if let Some(name) = &change.name
        && masters::taken(doc, at, name)
    {
        return Err(bad(ID, format!("{} is taken in this stencil", crate::error::shown(name))));
    }
    let universal = if change.name.is_some() { masters::universal_for(doc, at, ID)? } else { masters::Universal::Keep };
    s.edit_if(undo_label::MASTER_PROPERTIES, |doc| {
        let slot = doc.masters.get_mut(at).ok_or_else(|| failed(ID, "the master is no longer there"))?;
        let master = Arc::make_mut(slot);
        let changed = change.write(master, &universal)?;
        Ok((json!({ "stencil": target.id(), "master": master.id, "name": masters::named(master), "changed": changed }), changed))
    })
}

// ------------------------------------------------------------------------------------------------------------------------------------ parts

/// Lists the shapes of the active master window as a tree → `{document, master, shapes, rows, truncated}`.
fn parts(s: &mut Session, _: &Value) -> Result<Value> {
    const ID: &str = "master.parts";
    let window = s.active_document().clone();
    let master = s.side_info(&window).filter(|_| window.kind() == DocKind::Master).and_then(|info| info.master);
    let (Some(master), Some(doc)) = (master, s.document()) else {
        return Err(failed(ID, "The active document is no master window: master.edit opens one."));
    };
    let listing = master_window::listing(doc);
    Ok(json!({ "document": window.to_string(), "master": master, "shapes": listing.shapes, "rows": listing.rows, "truncated": listing.truncated }))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/master_window/tests.rs"]
mod tests;
