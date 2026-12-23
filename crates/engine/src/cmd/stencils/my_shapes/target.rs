//! Where Add to My Shapes puts the masters: the stencil `to` names, and how it is reached.
//!
//! A stencil open for editing is changed in its own document and stays unsaved. A file that is not open, or is open to read only, is read as a document held for the length of the command, changed
//! and written through the store, and the listing of an open one is made again from the result. A file that is not there is made.

use std::sync::Arc;

use diacraft_prefs::MyShapesName;
use serde_json::Value;

use super::copy::{Added, Picked};
use super::place;
use super::{STEP, add_all};
use crate::Session;
use crate::cmd::file::stencil_file;
use crate::error::{Result, bad, failed};
use crate::session::{DocId, SideKind, SideSpec, State};
use crate::stencil::{Remade, Units, editable};

const ID: &str = "master.add_to_my_shapes";

/// The id of the document a file that is not open is held as while it is changed. A stencil of the session never has it.
const TEMPORARY: &str = "my-shapes-write";

/// Where the masters go, as a call says it.
pub(super) enum Destination {
    /// The stencil called Favorites: the one there is, or one made as `Favorites.diacraft-stencil`.
    Favorites,
    /// A file of My Shapes that is there.
    Named(MyShapesName),
    /// A file that is not there: it is made.
    New(MyShapesName),
}

/// How the file is reached.
pub(super) enum Landing {
    /// A stencil open for editing, by its id: its own document is changed.
    Editing(String),
    /// A file of the store: read, changed and written. `open` is the id of the stencil that is open from it to read only, if one is.
    Disk { open: Option<String> },
}

/// The file the masters go to.
pub(super) struct Settled {
    pub name: MyShapesName,
    /// Whether the file is in the store now.
    pub exists: bool,
    pub landing: Landing,
}

impl Destination {
    /// `to` of a call: `favorites`, a file name, or `{new: name}`.
    pub(super) fn of(p: &Value, cmd: &str) -> Result<Destination> {
        const SHAPE: &str = "`to` must be `favorites`, the name of a file of My Shapes, or an object {new: name}";
        match p.get("to") {
            Some(Value::String(text)) if text.eq_ignore_ascii_case("favorites") => Ok(Destination::Favorites),
            Some(Value::String(text)) => place::exact(text, cmd).map(Destination::Named),
            Some(Value::Object(map)) => match (map.get("new"), map.len()) {
                (Some(Value::String(text)), 1) => place::making(text, cmd).map(Destination::New),
                _ => Err(bad(cmd, SHAPE)),
            },
            _ => Err(bad(cmd, SHAPE)),
        }
    }
}

/// Settles the file `to` names: it must be there for a name and for Favorites when one is, and must not be there for a new one.
pub(super) fn settle(s: &Session, to: &Destination) -> Result<Settled> {
    let files = super::files_of(s, ID)?;
    let (name, exists) = match to {
        Destination::Favorites => match files.iter().find(|f| f.name.stem().eq_ignore_ascii_case("favorites")) {
            Some(found) => (found.name.clone(), true),
            None => (place::making("Favorites", ID)?, false),
        },
        Destination::Named(name) => {
            if !files.iter().any(|f| &f.name == name) {
                return Err(failed(ID, format!("My Shapes has no stencil called {name}: see stencil.my_shapes, or give {{new: name}} to make one.")));
            }
            (name.clone(), true)
        }
        Destination::New(name) => {
            if files.iter().any(|f| &f.name == name) {
                return Err(failed(ID, format!("My Shapes has a stencil called {name} already: choose another name, or add to that one.")));
            }
            (name.clone(), false)
        }
    };
    let landing = match s.stencils().of_file(&place::path_of(&name)) {
        Some(held) if s.side_is_open(&DocId::Stencil(held.id().to_owned())) => Landing::Editing(held.id().to_owned()),
        Some(held) => Landing::Disk { open: Some(held.id().to_owned()) },
        None => Landing::Disk { open: None },
    };
    Ok(Settled { name, exists, landing })
}

/// The id of the stencil open from the file `name`, and whether it has unsaved changes.
pub(super) fn state_of(s: &Session, name: &MyShapesName) -> (Option<String>, bool) {
    let Some(held) = s.stencils().of_file(&place::path_of(name)) else { return (None, false) };
    let doc = DocId::Stencil(held.id().to_owned());
    let unsaved = s.document_entries().iter().any(|entry| entry.id == doc && entry.unsaved);
    (Some(held.id().to_owned()), unsaved)
}

/// Adds the masters to the stencil `id`, which is open for editing: one undo step in its history, and the file is not written.
pub(super) fn add_to_open(s: &mut Session, id: &str, picked: &[Picked], title: &str) -> Result<Vec<Added>> {
    s.in_document(ID, &DocId::Stencil(id.to_owned()), |s| s.edit(STEP, |doc| add_all(doc, picked, title)))
}

/// The document the file is changed as: what the file holds, or a blank stencil of the drawing's units with the title the file will have.
fn document_for(s: &Session, name: &MyShapesName, exists: bool, title: &str) -> Result<State> {
    if exists {
        return Ok(stencil_file::read_as_document(s, ID, &place::path_of(name))?.state);
    }
    let mut doc = editable::blank(ID, Units::of_drawing(s.document()))?;
    doc.title = Arc::from(title);
    Ok(State::fresh(Arc::new(doc)))
}

/// Reads the file (or makes a blank stencil), adds the masters, writes it back through the store at once, and lists again the stencil that is open from it to read only.
pub(super) fn write_back(
    s: &mut Session,
    name: &MyShapesName,
    open: Option<&str>,
    picked: &[Picked],
    title: &str,
    exists: bool,
) -> Result<Vec<Added>> {
    let state = document_for(s, name, exists, title)?;
    let kind = SideKind::Stencil { id: TEMPORARY.to_owned() };
    s.add_side(ID, SideSpec { kind, title: title.to_owned(), state })?;
    let temporary = DocId::Stencil(TEMPORARY.to_owned());
    let path = place::path_of(name);
    let done = s.in_document(ID, &temporary, |s| {
        let added = s.edit(STEP, |doc| add_all(doc, picked, title))?;
        let written = if exists { stencil_file::save_active(s, ID, false)? } else { stencil_file::save_active_as(s, ID, &path, false)? };
        Ok((added, written))
    });
    // The document was only the way to write the file: it goes whatever the answer, and nothing of it is kept.
    let taken = s.side_take(ID, &temporary);
    let (added, written) = done?;
    if let (Some(id), Ok(taken)) = (open, taken) {
        let bytes = written.get("bytes").and_then(Value::as_u64).unwrap_or(0);
        list_again(s, id, name, &taken.doc, bytes);
    }
    Ok(added)
}

/// Makes the listing of the stencil `id`, open to read only, again from the document the file was just written from.
fn list_again(s: &mut Session, id: &str, name: &MyShapesName, doc: &Arc<diacraft_doc::Document>, bytes: u64) {
    let Some(held) = s.stencils().get(id).cloned() else { return };
    let stamp = place::stamp(s, name, bytes);
    let file = Remade {
        name: None,
        canonical: Some(place::path_of(name)),
        file_bytes: bytes,
        stamp: Some(stamp),
        memory_bytes: diacraft_sheetxml::model::held_bytes_of([&**doc], u64::MAX),
    };
    let remade = held.remade(doc, file);
    s.stencils_mut().replace(remade);
}
