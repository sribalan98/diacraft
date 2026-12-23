//! `stencil.my_shapes` and `master.add_to_my_shapes`: the stencils a person keeps for themselves.
//!
//! The files are the session's store's ([`crate::Session::set_my_shapes_store`]). A stencil opened from them stands on a place that is no path of the disk ([`place`]), so that `stencil.open`,
//! `stencil.edit`, `stencil.save` and `stencil.save_as` read and write them through the store. **Add to My Shapes** copies masters into one of them ([`copy`]): a stencil that is open for
//! editing takes them unsaved, in one undo step, and any other file is read, changed and written back at once, the listing of an open one made again.

mod copy;
pub(in crate::cmd) mod place;
mod target;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Document;
use serde_json::{Value, json};

use self::copy::{Added, Picked, add_copy};
use self::target::{Destination, Landing};
use crate::cmd::{CommandSpec, always, has_document, optional_text, refuse_in_group};
use crate::error::{Result, bad, failed, shown};
use crate::file_access::Access;
use crate::session::DocId;
use crate::stencil::{self, MasterEntry, Units};
use crate::{Session, undo_label};

/// The most files `stencil.my_shapes` names: a last count says how many more there are.
const MAX_LISTED_FILES: usize = 256;

/// The label of the undo step that adds masters to a stencil that is open for editing.
pub(in crate::cmd::stencils::my_shapes) const STEP: &str = undo_label::ADD_TO_MY_SHAPES;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "stencil.my_shapes",
            "My Shapes",
            ["Home", "Shapes", "More Shapes"],
            None,
            "none",
            always,
            list
        ),
        cmd!(
            "master.add_to_my_shapes",
            "Add to My Shapes",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil the masters are copied from. It is `document` or left out for the drawing's own masters, a built-in or bundled stencil, an open stencil file, \
             or a stencil open for editing, as shape.drop takes it; masters: array of the masters to copy, 1 to 256. Each is the master's id (a whole number or its text) or its name; to: where they go. \
             It is `favorites` for the stencil called Favorites, made as Favorites.diacraft-stencil the first time, or the name of a file of My Shapes with its type (see stencil.my_shapes). It may also \
             be `{new: name}` for a stencil made with that name, which gets .diacraft-stencil when the name says no type and is refused when the file is there. Every master is added as a copy that is \
             never matched with one the stencil holds, and a name the stencil holds gains .1, .2 and so on. A target that is open for editing keeps the change unsaved, in one undo step named Add to My \
             Shapes. Any other target is read, changed and written at once, and a stencil open from it to read only is listed again. Nothing is changed when any master cannot be copied",
            has_document,
            add
        ),
    ]
}

// ---------------------------------------------------------------------------------------------------------------------------------------- list

/// Lists the stencil files of My Shapes → `{kept_in, files: [{name, title, type, bytes, open, editable}], count, more}`.
fn list(s: &mut Session, _: &Value) -> Result<Value> {
    const ID: &str = "stencil.my_shapes";
    let store = Arc::clone(s.my_shapes_store());
    let files = files_of(s, ID)?;
    let listed: Vec<Value> = files
        .iter()
        .take(MAX_LISTED_FILES)
        .map(|file| {
            let open = s.stencils().of_file(&place::path_of(&file.name)).map(|held| held.id().to_owned());
            let editable = open.as_ref().is_some_and(|id| s.side_is_open(&DocId::Stencil(id.clone())));
            json!({ "name": file.name.as_str(), "title": file.name.stem(), "type": file.name.kind().trim_start_matches('.'), "bytes": file.bytes, "open": open, "editable": editable })
        })
        .collect();
    Ok(json!({ "kept_in": store.kept_in().word(), "files": listed, "count": files.len(), "more": files.len().saturating_sub(MAX_LISTED_FILES) }))
}

/// The files of My Shapes the store has, when the folders automation may reach let it be looked at.
pub(in crate::cmd::stencils::my_shapes) fn files_of(s: &Session, cmd: &str) -> Result<Vec<diacraft_prefs::MyShapesFile>> {
    place::permit(s, None, Access::Read).map_err(|e| failed(cmd, e.to_string()))?;
    s.my_shapes_store().list().map_err(|e| failed(cmd, format!("My Shapes could not be listed: {e}")))
}

// ---------------------------------------------------------------------------------------------------------------------------------------- add

/// Copies the masters into a stencil of My Shapes → `{to, title, created, added: [{id, name, from}], open, unsaved}`.
fn add(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.add_to_my_shapes";
    let keys = crate::cmd::masters::master_keys(p, ID)?;
    let to = Destination::of(p, ID)?;
    let settled = target::settle(s, &to)?;
    if matches!(settled.landing, Landing::Disk { .. }) {
        refuse_in_group(s, ID)?;
    }
    let picked = pick(s, optional_text(p, "stencil", ID)?, &keys)?;
    let title = settled.name.stem().to_owned();
    let added = match settled.landing {
        Landing::Editing(id) => target::add_to_open(s, &id, &picked, &title)?,
        Landing::Disk { open } => target::write_back(s, &settled.name, open.as_deref(), &picked, &title, settled.exists)?,
    };
    let (open, unsaved) = target::state_of(s, &settled.name);
    let added_json: Vec<Value> =
        added.iter().map(|a| json!({ "id": a.id, "name": a.name, "from": a.from, "brought": a.brought, "notes": a.notes })).collect();
    Ok(json!({ "to": settled.name.as_str(), "title": title, "created": !settled.exists, "added": added_json, "open": open, "unsaved": unsaved }))
}

/// The masters the call names, in the stencil it names, made ready to copy: nothing is changed.
fn pick(s: &mut Session, from: Option<&str>, keys: &[String]) -> Result<Vec<Picked>> {
    const ID: &str = "master.add_to_my_shapes";
    match from {
        None | Some(stencil::document_stencil::ID) => pick_from_document(s, keys),
        Some(id) if stencil::named_stencil(id).is_some() => pick_built_in(s, id, keys),
        Some(id) => {
            let opened = crate::cmd::stencils::stencil_for_use(s, id, ID)?
                .ok_or_else(|| bad(ID, format!("no stencil `{}` is open (see stencil.list)", shown(id))))?;
            keys.iter().map(|key| from_listing(&opened, key, ID)).collect()
        }
    }
}

fn pick_from_document(s: &Session, keys: &[String]) -> Result<Vec<Picked>> {
    const ID: &str = "master.add_to_my_shapes";
    let doc = s.document_or(ID)?;
    let listed = stencil::document_stencil::opened(doc);
    keys.iter().map(|key| from_listing(&listed, key, ID)).collect()
}

/// The master `key` names in `listed`, with the document it is read from.
fn from_listing(listed: &stencil::OpenedStencil, key: &str, cmd: &str) -> Result<Picked> {
    let entry: &MasterEntry =
        listed.find(key).ok_or_else(|| bad(cmd, format!("no master `{}` in the stencil `{}` (see stencil.list)", shown(key), listed.id())))?;
    let (doc, position) = listed.source(entry).map_err(|why| failed(cmd, why))?;
    Ok(Picked { doc: doc.into_owned(), position })
}

/// The masters of a stencil that comes with DiaCraft, made in the drawing's units as a drop makes them, in a document of their own.
fn pick_built_in(s: &Session, id: &str, keys: &[String]) -> Result<Vec<Picked>> {
    const ID: &str = "master.add_to_my_shapes";
    let spec = stencil::named_stencil(id).ok_or_else(|| bad(ID, format!("no stencil `{}` is open (see stencil.list)", shown(id))))?;
    let units = Units::of_drawing(s.document());
    let mut doc: Document = stencil::editable::blank(ID, units)?;
    let mut places: HashMap<u32, usize> = HashMap::new();
    for (place, held) in doc.masters.iter().enumerate() {
        places.entry(held.id).or_insert(place);
    }
    let mut at = Vec::with_capacity(keys.len());
    for key in keys {
        let master = stencil::find_master_in(spec, key)
            .ok_or_else(|| bad(ID, format!("no master `{}` in the built-in stencil `{id}` (see stencil.list)", shown(key))))?;
        if stencil::editable::is_code(master) {
            return Err(failed(ID, format!("{} is made by a rule and not drawn, so it has no master to copy.", shown(key))));
        }
        let before = doc.masters.len();
        let made = stencil::ensure_master_in(&mut doc, master, units).map_err(|e| crate::draw::Problem::from(e).into_engine(ID))?;
        for place in before..doc.masters.len() {
            if let Some(held) = doc.masters.get(place) {
                places.entry(held.id).or_insert(place);
            }
        }
        let position = places.get(&made).copied().ok_or_else(|| failed(ID, "the master was not made"))?;
        at.push(position);
    }
    Ok(at.into_iter().map(|position| Picked { doc: doc.clone(), position }).collect())
}

/// Adds the masters to `doc`, one after the other, and says what was added. `title` is what the stencil is called.
pub(in crate::cmd::stencils::my_shapes) fn add_all(doc: &mut Document, picked: &[Picked], title: &str) -> Result<Vec<Added>> {
    const ID: &str = "master.add_to_my_shapes";
    let mut copying = stencil::Copying::of_picked();
    picked.iter().map(|one| add_copy(&mut copying, doc, one, title).map_err(|why| failed(ID, why))).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/my_shapes/tests.rs"]
mod tests;
