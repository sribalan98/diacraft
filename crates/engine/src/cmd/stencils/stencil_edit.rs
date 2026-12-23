//! A stencil that is edited: `stencil.new`, `stencil.edit`, `stencil.save` and `stencil.save_as`, and the close of one.
//!
//! An editable stencil is a document of the session beside the drawing ([`crate::session`]) with the id `stencil:<id>`, `<id>` being the id `stencil.list` gives the stencil. Its listing is
//! made again from the document after each change ([`crate::Session::relist_stencil`]). The master commands name it by `stencil`, and a program undoes them through `document.run`.
//! Nothing here asks a person anything: a refusal is words, and the window asks first.

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_sheetxml::model::held_bytes_of;
use serde_json::{Value, json};

use crate::cmd::masters::{self, Target};
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document, optional_text, required_text};
use crate::error::{Result, bad, failed, shown};
use crate::session::{DocId, SideKind, SideSpec, State};
use crate::stencil::editable::{self, Copied};
use crate::stencil::{self, MAX_OPEN_STENCILS, ModelCost, OpenedStencil, Remade, Units};
use crate::{Session, template};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "stencil.new",
            "New Stencil",
            ["Home", "Shapes", "More Shapes"],
            None,
            "units: text, optional, metric or us: the units of the stencil's page sheet, millimetres or inches (default: those of the system's measurement region). \
             The stencil is empty, open for editing, titled Stencil1, Stencil2 and so on in the session, and listed at once, and it has no file and no unsaved mark until a master is added: \
             save it with stencil.save_as",
            has_document,
            new
        ),
        cmd!(
            "stencil.edit",
            "Edit Stencil",
            ["Home", "Shapes", "More Shapes"],
            None,
            "stencil: text, the id of a stencil file that is open (see stencil.list), whose file is read again as a document so that a save splices into it. A stencil that comes with DiaCraft is refused (Save As makes a copy you can edit); \
             on: true or false, optional (default true). With false the editing ends, and it is refused while the stencil has unsaved changes, unless discard is true; \
             discard: true or false, optional (default false). With on false it drops the unsaved changes and lists the file as it is",
            has_document,
            edit
        ),
        cmd!(
            "stencil.save",
            "Save Stencil",
            ["Home", "Shapes", "More Shapes"],
            None,
            "stencil: text, the id of a stencil open for editing (see stencil.list). It is written to its own file, a .vssx or .vssm spliced into the file and a .diacraft-stencil written whole. A stencil that has no file is refused (use stencil.save_as); \
             force: true to save over the file even if something else has changed it on the disk after it was read or last saved (false when left out)",
            has_document,
            save
        ),
        cmd!(
            "stencil.save_as",
            "Save Stencil As",
            ["Home", "Shapes", "More Shapes"],
            None,
            "stencil: text, the id of a stencil in stencil.list. One open for editing is written to path, and the file written becomes its file, titled by the file's name. A stencil that comes with DiaCraft or is open to read only is copied: its \
             masters are written to path as a stencil of their own, which then opens read only after the original's title, and the original stays. A copy of a stencil that holds more than 4,096 masters a person sees is refused in words, and no \
             file is written; path: where to write it. It is .diacraft-stencil, .vssx or .vssm and no other type; my_shapes: text, instead of path, a name in My Shapes, which gets .diacraft-stencil when it says no type. It is written through the \
             session's store (see stencil.my_shapes) and not to a path of the disk; force: true to save over the file. It does so even if something else has changed it on the disk after it was read or last saved (false when left out)",
            has_document,
            save_as
        ),
    ]
}

/// What a refusal says when as many stencils are open as may be.
fn full_words() -> String {
    format!("{MAX_OPEN_STENCILS} stencils are open, and that is the most: close one with stencil.close first")
}

/// The answer about a stencil open for editing: its listing as `stencil.open` answers one, `document_id` (its id as a document), `editable` and `unsaved`.
fn answer(s: &Session, stencil: &OpenedStencil) -> Value {
    let mut v = stencil.to_json();
    let doc = DocId::Stencil(stencil.id().to_owned());
    let unsaved = s.document_entries().iter().any(|entry| entry.id == doc && entry.unsaved);
    if let Some(map) = v.as_object_mut() {
        map.remove("builtin");
        map.insert("document_id".to_owned(), json!(doc.to_string()));
        map.insert("editable".to_owned(), json!(true));
        map.insert("unsaved".to_owned(), json!(unsaved));
    }
    v
}

/// Adds the stencil that `doc` is to the list and to the documents of the session, open for editing, with no file: it is given the next id, and the next title unless `titled` names one. → the stencil.
fn add_editable(s: &mut Session, cmd: &str, doc: Document, titled: Option<String>) -> Result<Arc<OpenedStencil>> {
    s.stencils().room_for_one().map_err(|_| failed(cmd, full_words()))?;
    let doc = Arc::new(doc);
    let id = s.stencils_mut().next_id();
    let name = match titled {
        Some(title) => title,
        None => s.stencils_mut().next_title(),
    };
    let stencil = OpenedStencil::over(id.clone(), name.clone(), None, 0, ModelCost::default(), Arc::clone(&doc));
    s.add_side(cmd, SideSpec { kind: SideKind::Stencil { id }, title: name, state: State::fresh(doc) })?;
    s.stencils_mut().try_add(stencil, None).map_err(|_| failed(cmd, full_words()))
}

/// Makes an empty stencil, open for editing → the stencil as `stencil.open` answers one, and `document_id`, `editable`, `unsaved`, `units`, `save_type` (the type a Save dialog offers first).
fn new(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.new";
    let units = match optional_text(p, "units", ID)? {
        None => template::system_units(),
        Some("metric") => Units::Metric,
        Some("us") => Units::Us,
        Some(_) => return Err(bad(ID, "units must be metric or us")),
    };
    let stencil = add_editable(s, ID, editable::blank(ID, units)?, None)?;
    let mut done = answer(s, &stencil);
    if let Some(map) = done.as_object_mut() {
        map.insert("units".to_owned(), json!(units.word()));
        map.insert("save_type".to_owned(), json!(stencil::NEW_STENCIL_TYPE));
    }
    Ok(done)
}

// ---------------------------------------------------------------------------------------------------------------------------------------- edit

/// Opens a stencil file for editing, or ends it → the stencil, as `stencil.new` answers it, and `changed_on_disk` and `warnings` when the editing began.
fn edit(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.edit";
    let id = required_text(p, "stencil", ID)?;
    let on = optional_bool(p, "on", ID)?.unwrap_or(true);
    let discard = optional_bool(p, "discard", ID)?.unwrap_or(false);
    if let Some(words) = masters::shipped_words(id) {
        return Err(failed(ID, words));
    }
    let held = s.stencils().get(id).cloned().ok_or_else(|| bad(ID, format!("no stencil `{}` is open (see stencil.list)", shown(id))))?;
    if on { begin(s, &held) } else { end(s, &held, discard) }
}

fn begin(s: &mut Session, held: &Arc<OpenedStencil>) -> Result<Value> {
    const ID: &str = "stencil.edit";
    let id = held.id();
    if s.side_is_open(&DocId::Stencil(id.to_owned())) {
        let mut done = answer(s, held);
        if let Some(map) = done.as_object_mut() {
            map.insert("already_editable".to_owned(), json!(true));
        }
        return Ok(done);
    }
    let Some(path) = held.file_path() else {
        return Err(failed(ID, format!("{} has no file to read: close it with stencil.close", shown(held.name()))));
    };
    let read = crate::cmd::file::stencil_file::read_as_document(s, ID, path)?;
    let changed = held.stamp().is_some_and(|then| then != read.stamp);
    s.add_side(ID, SideSpec { kind: SideKind::Stencil { id: id.to_owned() }, title: held.name().to_owned(), state: read.state })?;
    s.relist_stencil(id);
    let now = s.stencils().get(id).cloned().ok_or_else(|| failed(ID, "the stencil is no longer open"))?;
    let mut done = answer(s, &now);
    if let Some(map) = done.as_object_mut() {
        map.insert("changed_on_disk".to_owned(), json!(changed));
        map.insert("warnings".to_owned(), json!(read.warnings));
    }
    Ok(done)
}

fn end(s: &mut Session, held: &Arc<OpenedStencil>, discard: bool) -> Result<Value> {
    const ID: &str = "stencil.edit";
    let id = held.id();
    let doc = DocId::Stencil(id.to_owned());
    if !s.side_is_open(&doc) {
        let mut done = held.to_json();
        if let Some(map) = done.as_object_mut() {
            map.remove("builtin");
            map.insert("editable".to_owned(), json!(false));
        }
        return Ok(done);
    }
    // First: a stencil with no file has nothing to go back to, so neither a save nor a discard ends its editing.
    if held.file_path().is_none() {
        return Err(failed(ID, format!("{} has no file yet: save it with stencil.save_as, or close it with stencil.close", shown(held.name()))));
    }
    refuse_unsaved(s, held.name(), &doc, discard, "stencil.save", ID)?;
    let taken = s.side_take(ID, &doc)?;
    // The listing is of the document the file holds when the changes are dropped, and of the document as it is otherwise.
    let back = if taken.unsaved { taken.clean } else { taken.doc };
    let file = Remade {
        name: None,
        canonical: held.file_path().map(Path::to_path_buf),
        file_bytes: held.file_bytes(),
        stamp: held.stamp(),
        memory_bytes: held_bytes_of([&*back], u64::MAX),
    };
    let remade = held.remade(&back, file);
    let mut done = remade.to_json();
    s.stencils_mut().replace(remade);
    if let Some(map) = done.as_object_mut() {
        map.remove("builtin");
        map.insert("editable".to_owned(), json!(false));
        map.insert("discarded".to_owned(), json!(taken.unsaved));
    }
    Ok(done)
}

/// Refuses in words a stencil with unsaved changes that is about to be closed or ended, unless `discard`. `save` is the command that can save it.
fn refuse_unsaved(s: &Session, name: &str, doc: &DocId, discard: bool, save: &str, cmd: &str) -> Result<()> {
    let unsaved = s.document_entries().iter().any(|entry| &entry.id == doc && entry.unsaved);
    if unsaved && !discard {
        return Err(failed(cmd, format!("{} has unsaved changes: save them with {save}, or give discard: true to drop them", shown(name))));
    }
    Ok(())
}

/// What `stencil.close` does first for a stencil that is open for editing: refuses it in words with unsaved changes unless `discard`, and a master window of it that is open
/// refuses it too, and then takes it out of the documents of the session. Nothing for any other id.
pub(in crate::cmd) fn close_editable(s: &mut Session, id: &str, discard: bool, cmd: &str) -> Result<()> {
    if !DocId::is_stencil_id(id) {
        return Ok(());
    }
    let doc = DocId::Stencil(id.to_owned());
    if !s.side_is_open(&doc) {
        return Ok(());
    }
    let held = s.stencils().get(id);
    let name = held.map_or_else(|| id.to_owned(), |held| held.name().to_owned());
    let save = if held.is_some_and(|held| held.file_path().is_none()) { "stencil.save_as" } else { "stencil.save" };
    refuse_unsaved(s, &name, &doc, discard, save, cmd)?;
    s.side_take(cmd, &doc)?;
    Ok(())
}

/// Marks the stencils of a `stencil.list` answer that are open for editing: `editable` true, `unsaved`, and `document_id`, their id as a document.
pub(in crate::cmd) fn mark_editable(s: &Session, answer: &mut Value) {
    let open: Vec<(String, bool)> = s
        .document_entries()
        .into_iter()
        .filter_map(|entry| match entry.id {
            DocId::Stencil(id) => Some((id, entry.unsaved)),
            _ => None,
        })
        .collect();
    let Some(list) = answer.get_mut("stencils").and_then(Value::as_array_mut) else { return };
    for entry in list.iter_mut() {
        let found = entry.get("id").and_then(Value::as_str).and_then(|id| open.iter().find(|(open_id, _)| open_id == id));
        let Some((id, unsaved)) = found.cloned() else { continue };
        if let Some(map) = entry.as_object_mut() {
            map.insert("editable".to_owned(), json!(true));
            map.insert("unsaved".to_owned(), json!(unsaved));
            map.insert("document_id".to_owned(), json!(DocId::Stencil(id).to_string()));
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------- save

/// The id of the stencil open for editing that `stencil` names, or the refusal in words: a stencil that comes with DiaCraft, a stencil that is open to read only, and an id that is none.
fn editable_named(s: &Session, id: &str, cmd: &str) -> Result<String> {
    match masters::resolve(s, Some(id), cmd)? {
        Target::Stencil(found) => Ok(found),
        Target::Drawing => Err(failed(cmd, "the Document Stencil is the drawing's own masters: save the drawing with file.save")),
    }
}

/// Adds `stencil` to the answer of a save.
fn saved(mut answer: Value, id: &str) -> Value {
    if let Some(map) = answer.as_object_mut() {
        map.insert("stencil".to_owned(), json!(id));
    }
    answer
}

/// Writes a stencil open for editing to its own file → the answer of a save, and `stencil`.
fn save(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.save";
    let force = optional_bool(p, "force", ID)?.unwrap_or(false);
    let id = editable_named(s, required_text(p, "stencil", ID)?, ID)?;
    let done = s.in_document(ID, &DocId::Stencil(id.clone()), |s| crate::cmd::file::stencil_file::save_active(s, ID, force))?;
    s.refile_stencil(&id);
    Ok(saved(done, &id))
}

/// Writes a stencil to `path`: one open for editing becomes the file, and one that comes with DiaCraft or is open to read only is copied.
fn save_as(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.save_as";
    let id = required_text(p, "stencil", ID)?;
    let place;
    let path = match (optional_text(p, "path", ID)?, optional_text(p, "my_shapes", ID)?) {
        (Some(_), Some(_)) => return Err(bad(ID, "give `path` (a file) or `my_shapes` (a name in My Shapes), not both")),
        (None, Some(name)) => {
            place = crate::cmd::my_shapes::place::path_of(&crate::cmd::my_shapes::place::making(name, ID)?);
            place.as_path()
        }
        _ => Path::new(required_text(p, "path", ID)?),
    };
    let force = optional_bool(p, "force", ID)?.unwrap_or(false);
    crate::cmd::file::stencil_file::check_stencil_type(ID, path)?;
    // A share or device that automation may not reach is refused before anything is looked at or changed (the look for an open stencil's file follows links).
    crate::file_access::refuse_unreached(path, crate::file_access::Access::Write)
        .map_err(|why| failed(ID, format!("the stencil could not be saved: {why}")))?;
    if DocId::is_stencil_id(id) && s.side_is_open(&DocId::Stencil(id.to_owned())) {
        return save_editable_as(s, id, path, force);
    }
    copy_to(s, id, path, force)
}

/// Refuses a name that is the file of another open stencil: two stencils would stand on one file.
fn refuse_if_open_elsewhere(s: &Session, id: &str, path: &Path) -> Result<()> {
    let place = if crate::memfs::active() || crate::cmd::my_shapes::place::name_of(path).is_some() {
        Some(path.to_path_buf())
    } else {
        std::fs::canonicalize(path).ok()
    };
    match place.as_deref().and_then(|place| s.stencils().of_file(place)) {
        Some(other) if other.id() != id => Err(failed(
            "stencil.save_as",
            format!("{} is open from that file: close it with stencil.close first, or choose another file name", shown(other.name())),
        )),
        _ => Ok(()),
    }
}

fn save_editable_as(s: &mut Session, id: &str, path: &Path, force: bool) -> Result<Value> {
    const ID: &str = "stencil.save_as";
    refuse_if_open_elsewhere(s, id, path)?;
    // The title is the file's name without its type, so that what a .vssx says of its title is that name and not Untitled.
    let title = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).filter(|stem| !stem.trim().is_empty());
    let done = s.in_document(ID, &DocId::Stencil(id.to_owned()), |s| {
        if let Some(title) = &title {
            s.edit_view(ID, |doc| {
                let changed = *doc.title != *title;
                if changed {
                    doc.title = Arc::from(title.as_str());
                }
                Ok(((), changed))
            })?;
        }
        let done = crate::cmd::file::stencil_file::save_active_as(s, ID, path, force)?;
        // No step of the history takes the name back.
        if let Some(title) = &title {
            s.keep_title(title);
        }
        Ok(done)
    })?;
    s.refile_stencil(id);
    Ok(saved(done, id))
}

/// The copy of the stencil `id`, a document, and the title the copy is called by: a built-in stencil's masters made in the drawing's units, or the masters an open or bundled stencil lists.
fn copy_of(s: &mut Session, id: &str, cmd: &str) -> Result<(Copied, String)> {
    let units = Units::of_drawing(s.document());
    if id == stencil::document_stencil::ID {
        return Err(failed(cmd, "the Document Stencil is the drawing's own masters: they are saved with the drawing"));
    }
    if let Some(spec) = stencil::named_stencil(id) {
        return Ok((editable::copy_of_built_in(cmd, spec, units)?, spec.name.to_owned()));
    }
    let held = match crate::cmd::stencils::stencil_for_use(s, id, cmd)? {
        Some(found) => found,
        None => return Err(bad(cmd, format!("no stencil `{}` is open (see stencil.list)", shown(id)))),
    };
    Ok((editable::copy_of_opened(cmd, &held, units)?, held.name().to_owned()))
}

/// Writes the masters of a stencil that is not open for editing to `path` as a new stencil, which then opens read only after the original's title → `{copy_of, path, masters, left_out,
/// stencil}`, `stencil` being the answer of `stencil.open` for the copy.
fn copy_to(s: &mut Session, id: &str, path: &Path, force: bool) -> Result<Value> {
    const ID: &str = "stencil.save_as";
    refuse_if_open_elsewhere(s, "", path)?;
    let (mut copied, title) = copy_of(s, id, ID)?;
    copied.doc.title = Arc::from(title.as_str());
    let (masters, left_out) = (copied.masters, copied.left_out);
    let made = add_editable(s, ID, copied.doc, Some(title))?;
    let temporary = DocId::Stencil(made.id().to_owned());
    s.in_document(ID, &temporary, |s| crate::cmd::file::stencil_file::save_active_as(s, ID, path, force))?;
    // The copy was only the way to write the file: it is closed, and the file is opened as any stencil file is.
    s.side_take(ID, &temporary)?;
    s.stencils_mut().close(made.id());
    let opened = s.execute("stencil.open", &json!({ "path": path.to_string_lossy() }))?;
    Ok(json!({ "copy_of": id, "path": shown(&path.to_string_lossy()), "masters": masters, "left_out": left_out, "stencil": opened }))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/stencil_edit/tests.rs"]
mod tests;
