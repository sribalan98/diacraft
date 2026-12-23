//! `master.new`, `master.from_shapes`, `master.copy_to`, `master.cut`, `master.paste` and `master.move`: masters into the Document Stencil and into a stencil open for editing.
//!
//! Each command acts on the masters the `stencil` of the call names, as `master.rename` does (`masters::resolve`: the drawing's own or a stencil open for editing, and no other), runs in that
//! document so that its undo step is the document's, and leaves the listing of a stencil to `Session::in_document`. A copy is always added, and a name the list holds gains `.1`,
//! `.2` and so on. A paste of instances that hold nothing of their own is a copy of their masters, and a paste of anything else is one master made of the shapes.
//! A cut leaves the masters on the clipboard as `stencil.copy` does and deletes them as `master.delete` does, in one step. The work on the masters themselves is in `stencil::master_add`.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_MASTERS};
use serde_json::{Value, json};

use crate::cmd::clipboard::can_paste;
use crate::cmd::master_window::Change;
use crate::cmd::masters::{self, Target, apart};
use crate::cmd::params::{optional_whole, required_ids};
use crate::cmd::{CommandSpec, has_document, optional_text, required_text, required_u32};
use crate::draw;
use crate::error::{Result, bad, failed, shown};
use crate::session::DocId;
use crate::stencil::master_add::{self, MAX_STENCIL_MASTERS, Scratch};
use crate::stencil::{self, Units, document_stencil};
use crate::{Session, undo_label};

/// What a step that adds masters is called, and what it puts them at.
struct Adding<'a> {
    cmd: &'static str,
    label: &'static str,
    target: &'a Target,
    at: Option<usize>,
}

// ---------------------------------------------------------------------------------------------------------------------------------- copy to

/// A master of a stencil, in a document of its own that holds it.
struct Source {
    doc: Document,
    position: usize,
}

#[expect(clippy::too_many_lines, reason = "command table")]
pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "master.new",
            "New Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil that gets the master. It is `document` or left out for the drawing's own masters (the Document \
             Stencil). It may also be a stencil open for editing (stencil.new, stencil.edit), and no other stencil; name: text, optional, 1 to 255 characters \
             with no control character. No other master of the stencil holds it in any case (default: Master.n, the first of Master.0, Master.1 and so on \
             that no master holds); prompt: text, optional. At most 512 characters with no control character, the tile's tooltip; keywords: text, optional, \
             at most 1000 characters with no control character. They are the words a shape search finds the master by (its ShapeKeywords cell); icon_size: \
             whole number from 0 to 4, optional. The size of the master's icon as the file keeps it: 1 normal, 2 tall, 3 wide, 4 double; align_name: whole \
             number from 0 to 3, optional. Where the master's name stands under its icon as the file keeps it: 1 left, 2 centre, 3 right; match_by_name: true \
             or false, optional, whether a shape is matched to the master by name. The master has no shapes and a page sheet with the size and the scale of \
             the stencil's page, goes last, and is one undo step named `New Master` in the stencil's document. The answer is {stencil, id, name}",
            has_document,
            new
        ),
        cmd!(
            "master.from_shapes",
            "Add Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, as master.new takes it; page: whole number. The id of the page the shapes are on, in the document that is \
             active; shapes: array of whole numbers, 1 to 5000 ids of the shapes, each a group with its members; name: text, optional, as \
             master.new takes it. The default is the name of the master the first shape stands for, else Master.n; at: whole number, optional. \
             The place among the stencil's masters counted from 0, past the end is last (default: last). The shapes are copied into one master \
             made for them, plain (a master's shapes name no master). The lower-left corner of their joint box is at the origin of the master's \
             page and the page is the size of that box, and the styles, colours and faces they use are brought into the stencil. The shapes on \
             the page are not changed. One undo step named Add Master in the stencil's document. The answer is {stencil, id, name}",
            has_document,
            from_shapes
        ),
        cmd!(
            "master.copy_to",
            "Copy Master",
            ["Home", "Shapes"],
            None,
            "from: text, the id of the stencil the masters are copied from. It is `document` for the drawing's own masters, a built-in or bundled stencil, a stencil file that is open, or a stencil open for editing, which may be the one copied into; \
             masters: array of the masters to copy. They are 1 to 256, each the master's id (a whole number or its text) or its name as shape.drop takes it; \
             stencil: text, optional, as master.new takes it; \
             at: whole number, optional. The place of the first copy among the stencil's masters counted from 0, past the end is last (default: last). \
             Each copy is added, whatever the stencil holds, and keeps its name where the stencil holds none like it, else the name with .1, .2 and so on. It keeps its BaseID and has a UniqueID of its own when the stencil holds one that starts as it does. \
             One undo step named Add Master in the stencil's document. The answer is {stencil, added: [{id, name}], notes}",
            has_document,
            copy_to
        ),
        cmd!(
            "master.cut",
            "Cut",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, as master.new takes it; \
             masters: array of the masters to cut, 1 to 256, each the master's id (a whole number or its text) or its name. \
             The masters are put on the session's clipboard as stencil.copy puts them, and deleted as master.delete deletes them, so that a master something uses is refused and nothing is cut. \
             One undo step named Cut in the stencil's document. The answer is {stencil, cut: [{id, name}]}",
            has_document,
            cut
        ),
        cmd!(
            "master.paste",
            "Paste",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, as master.new takes it; at: whole number, optional, the place of the first master among the stencil's masters counted from 0, past \
             the end is last (default: last). When every shape on the clipboard is an instance of a master that holds nothing of its own but its place, as stencil.copy \
             leaves them, the masters they stand for are added. That is one for each, in order, as master.copy_to adds them. Any other copy of shapes becomes one master \
             made for it, as master.from_shapes makes it. One undo step named Paste in the stencil's document. The answer is {stencil, added: [{id, name}]}",
            can_paste,
            paste
        ),
        cmd!(
            "master.move",
            "Move Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, as master.new takes it; \
             masters: array of the masters to move, 1 to 256. Each is the master's id (a whole number or its text) or its name; \
             to: whole number, the place the first of them is put at among the stencil's other masters counted from 0, past the end is last. \
             The masters keep their order in the stencil, whatever order they are named in. A move that changes nothing is no undo step, and a move is one named Move Master in the stencil's document. The answer is {stencil, moved, changed}",
            has_document,
            move_masters
        ),
    ]
}

// ---------------------------------------------------------------------------------------------------------------------------------- shared

/// The list's place for a number a call gives: a number too large for the platform is the end.
fn place_of(n: Option<u32>) -> Option<usize> {
    n.map(|n| usize::try_from(n).unwrap_or(usize::MAX))
}

/// The title of the list of masters, as a refusal names it.
fn title_of(s: &Session, target: &Target) -> String {
    match target {
        Target::Drawing => document_stencil::TITLE.to_owned(),
        Target::Stencil(id) => s.side_info(&DocId::Stencil(id.clone())).map_or_else(|| id.clone(), |info| info.title),
    }
}

/// Refuses in words when `adding` masters would take the list past what it may hold (section 11 of the design: 4,096 in a stencil).
fn room(s: &Session, doc: &Document, target: &Target, adding: usize, cmd: &str) -> Result<()> {
    let (most, words) = match target {
        Target::Drawing => (MAX_MASTERS, format!("The drawing holds {MAX_MASTERS} masters, the most it may hold.")),
        Target::Stencil(_) => {
            (MAX_STENCIL_MASTERS, format!("{} holds 4,096 masters, the most a stencil may hold here.", shown(&title_of(s, target))))
        }
    };
    if doc.masters.len().saturating_add(adding) > most { Err(failed(cmd, words)) } else { Ok(()) }
}

/// The name a master has when the call gives none: the first of Master.0, Master.1 and so on that no master of `doc` holds.
fn free_name(doc: &Document) -> String {
    let held = masters::held_names(doc, usize::MAX, format!("master.{}", doc.masters.len()).len());
    let free = (0..=doc.masters.len()).find(|n| !held.contains(&format!("master.{n}")));
    format!("Master.{}", free.unwrap_or(doc.masters.len()))
}

/// The text a new master's identity is made from: the name, how many masters there are, the time, and a number the process makes at random where it can, so that two stencils made on one second
/// give their first master two identities.
fn seed(s: &Session, name: &str, doc: &Document) -> String {
    let random = RandomState::new().build_hasher().finish();
    format!("{name}|{}|{}|{random:016x}", doc.masters.len(), s.now().unwrap_or(0))
}

/// The name a master that was copied or pasted has: its own when the list holds none like it, else numbered. Both `Name` and `NameU` are kept apart, as `master.rename` keeps them from another master's.
fn keep_apart(doc: &mut Document, id: u32, cmd: &str) -> Result<()> {
    let Some(at) = doc.masters.iter().position(|m| m.id == id) else { return Ok(()) };
    let Some(master) = doc.masters.get(at) else { return Ok(()) };
    let (name, universal) = (master.name.clone(), master.name_u.clone());
    let clash = |held: &Option<Arc<str>>| held.as_deref().is_some_and(|held| masters::taken(doc, at, held));
    if !(clash(&name) || clash(&universal)) {
        return Ok(());
    }
    let numbered = |held: &Option<Arc<str>>, k: usize| held.as_deref().map(|held| format!("{held}.{k}"));
    let last = doc.masters.len().saturating_add(1);
    let longest = [numbered(&name, last), numbered(&universal, last)].into_iter().flatten().map(|text| text.to_lowercase().len()).max().unwrap_or(0);
    let held = masters::held_names(doc, at, longest);
    let free =
        |k: usize| ![numbered(&name, k), numbered(&universal, k)].into_iter().flatten().any(|candidate| held.contains(&candidate.to_lowercase()));
    let k = (1..=last).find(|k| free(*k)).ok_or_else(|| failed(cmd, "no number is free to keep the copy's name apart"))?;
    let slot = doc.masters.get_mut(at).ok_or_else(|| failed(cmd, "the master is no longer there"))?;
    let master = Arc::make_mut(slot);
    master.name = numbered(&name, k).map(|text| Arc::from(text.as_str()));
    master.name_u = numbered(&universal, k).map(|text| Arc::from(text.as_str()));
    Ok(())
}

/// The masters named in `ids` as `{id, name}`, for an answer.
fn listed(doc: &Document, ids: &[u32]) -> Vec<Value> {
    ids.iter().filter_map(|id| doc.master(*id)).map(|master| json!({ "id": master.id, "name": masters::named(master) })).collect()
}

// ---------------------------------------------------------------------------------------------------------------------------------- new

/// Adds an empty master → `{stencil, id, name}`.
fn new(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.new";
    let mut change = Change::read(p, ID, false)?;
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let given = change.name.take();
    s.in_document(ID, &target.owner(), |s| {
        let doc = s.document_or(ID)?;
        room(s, doc, &target, 1, ID)?;
        let name = match given {
            Some(name) if masters::taken(doc, usize::MAX, &name) => return Err(bad(ID, format!("{} is taken in this stencil", shown(&name)))),
            Some(name) => name,
            None => free_name(doc),
        };
        let seed = seed(s, &name, doc);
        let id = s.edit(undo_label::NEW_MASTER, |doc| {
            let mut master = master_add::blank(doc, &seed).map_err(|problem| problem.into_engine(ID))?;
            change.write(&mut master, &masters::Universal::Follow)?;
            masters::write_name(&mut master, &name, &masters::Universal::Follow);
            master_add::add(doc, master, None).map_err(|problem| problem.into_engine(ID))
        })?;
        Ok(json!({ "stencil": target.id(), "id": id, "name": name }))
    })
}

// ---------------------------------------------------------------------------------------------------------------------------------- from shapes

/// Adds one master made of page shapes → `{stencil, id, name}`.
fn from_shapes(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.from_shapes";
    let page = required_u32(p, "page", ID)?;
    let shapes = required_ids(p, "shapes", ID)?;
    let given = optional_text(p, "name", ID)?.map(str::to_owned);
    if let Some(name) = &given {
        masters::check_name(name).map_err(|rule| bad(ID, rule))?;
    }
    let at = place_of(optional_whole(p, "at", ID)?);
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    // The shapes are on a page of the document that is active, which is not the stencil's when the stencil is another document.
    let source = s.document_or(ID)?.clone();
    let clip = draw::copy_shapes(&source, page, &shapes).map_err(|problem| problem.into_engine(ID))?;
    let scratch = master_add::paste_apart(&source, &clip, Some(page)).map_err(|problem| problem.into_engine(ID))?;
    let adding = Adding { cmd: ID, label: undo_label::ADD_MASTER, target: &target, at };
    s.in_document(ID, &target.owner(), |s| made_of_shapes(s, &scratch, given, &adding))
}

/// Adds the master the shapes of `scratch` make to the active document.
fn made_of_shapes(s: &mut Session, scratch: &Scratch, given: Option<String>, adding: &Adding<'_>) -> Result<Value> {
    let Adding { cmd, label, target, at } = *adding;
    let doc = s.document_or(cmd)?;
    room(s, doc, target, 1, cmd)?;
    let name = match given {
        Some(name) if masters::taken(doc, usize::MAX, &name) => return Err(bad(cmd, format!("{} is taken in this stencil", shown(&name)))),
        Some(name) => name,
        None => scratch.first_master_name().map_or_else(|| free_name(doc), |first| apart(doc, &first)),
    };
    let seed = seed(s, &name, doc);
    let id = s.edit(label, |doc| {
        let mut master = scratch.master_for(doc, &seed).map_err(|problem| problem.into_engine(cmd))?;
        masters::write_name(&mut master, &name, &masters::Universal::Follow);
        master_add::add(doc, master, at).map_err(|problem| problem.into_engine(cmd))
    })?;
    Ok(json!({ "stencil": target.id(), "id": id, "name": name }))
}

/// The master `key` of the stencil `from`, as a copy takes it: where it is in a document that holds it.
fn source_master(s: &mut Session, from: &str, key: &str, units: Units) -> Result<Source> {
    const ID: &str = "master.copy_to";
    if from == document_stencil::ID {
        let doc = s.document_of(&DocId::Drawing).ok_or_else(|| failed(ID, "no document open"))?;
        let position = document_stencil::opened(&doc).find(key).map(|entry| entry.position);
        let position = position.ok_or_else(|| bad(ID, format!("no master `{}` in the Document Stencil (see stencil.list)", shown(key))))?;
        return Ok(Source { doc: Document::clone(&doc), position });
    }
    if let Some(built_in) = stencil::named_stencil(from) {
        let spec = stencil::find_master_in(built_in, key)
            .ok_or_else(|| bad(ID, format!("no master `{}` in the built-in stencil `{}` (see stencil.list)", shown(key), shown(from))))?;
        if stencil::editable::is_code(spec) {
            return Err(failed(ID, format!("{} is made by code and has no master to copy", shown(spec.name))));
        }
        let mut scratch = Document::new_blank();
        let id = stencil::ensure_master_in(&mut scratch, spec, units).map_err(|why| draw::Problem::from(why).into_engine(ID))?;
        let position = scratch.masters.iter().position(|m| m.id == id).ok_or_else(|| failed(ID, "the master could not be had"))?;
        return Ok(Source { doc: scratch, position });
    }
    let opened = crate::cmd::stencils::stencil_for_use(s, from, ID)?
        .ok_or_else(|| bad(ID, format!("no stencil `{}` is open (see stencil.list)", shown(from))))?;
    let entry = opened
        .find(key)
        .cloned()
        .ok_or_else(|| bad(ID, format!("no master `{}` in the stencil `{}` (see stencil.list)", shown(key), shown(opened.id()))))?;
    let (doc, position) = opened.source(&entry).map_err(|why| failed(ID, why))?;
    Ok(Source { doc: doc.into_owned(), position })
}

/// Copies masters of other stencils → `{stencil, added: [{id, name}], notes}`.
fn copy_to(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.copy_to";
    let from = required_text(p, "from", ID)?.to_owned();
    let keys = masters::master_keys(p, ID)?;
    let at = place_of(optional_whole(p, "at", ID)?);
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let units = Units::of_drawing(s.document_of(&target.owner()).as_deref());
    let sources = keys.iter().map(|key| source_master(s, &from, key, units)).collect::<Result<Vec<Source>>>()?;
    let adding = Adding { cmd: ID, label: undo_label::ADD_MASTER, target: &target, at };
    s.in_document(ID, &target.owner(), |s| copies_in_active(s, &sources, &adding))
}

/// Adds a copy of each of `sources` to the active document, in order, from the place the step names.
fn copies_in_active(s: &mut Session, sources: &[Source], adding: &Adding<'_>) -> Result<Value> {
    let Adding { cmd, label, target, at } = *adding;
    let doc = s.document_or(cmd)?;
    room(s, doc, target, sources.len(), cmd)?;
    let (added, notes) = s.edit(label, |doc| {
        let (mut ids, mut notes) = (Vec::with_capacity(sources.len()), Vec::new());
        let mut copying = stencil::Copying::of_picked();
        for (k, source) in sources.iter().enumerate() {
            let brought = copying.add(doc, &source.doc, source.position).map_err(|why| failed(cmd, format!("the master cannot be copied: {why}")))?;
            keep_apart(doc, brought.id, cmd)?;
            if let Some(at) = at {
                master_add::put_at(doc, brought.id, at.saturating_add(k));
            }
            ids.push(brought.id);
            notes.extend(brought.notes);
        }
        Ok((listed(doc, &ids), notes))
    })?;
    Ok(json!({ "stencil": target.id(), "added": added, "notes": notes }))
}

// ---------------------------------------------------------------------------------------------------------------------------------- cut and paste

/// Cuts masters → `{stencil, cut: [{id, name}]}`.
fn cut(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.cut";
    let keys = masters::master_keys(p, ID)?;
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let before = s.clipboard().cloned();
    let entries: Vec<Value> = keys.iter().map(|key| json!({ "master": key, "stencil": target.id() })).collect();
    crate::cmd::stencil_copy::copy(s, &json!({ "masters": entries }))?;
    let done = s.in_document(ID, &target.owner(), |s| masters::delete_in_active(s, &keys, &target, undo_label::CUT_MASTER));
    match done {
        Ok(deleted) => Ok(json!({ "stencil": target.id(), "cut": deleted["deleted"] })),
        Err(refused) => {
            // A cut that is refused leaves the clipboard as it was.
            s.set_clipboard(before);
            Err(refused)
        }
    }
}

/// Pastes the clipboard as masters → `{stencil, added: [{id, name}]}`.
fn paste(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.paste";
    let at = place_of(optional_whole(p, "at", ID)?);
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let clip = s.clipboard().filter(|clip| !clip.is_empty()).cloned().ok_or_else(|| failed(ID, "The clipboard holds no shapes."))?;
    let base = s.document_or(ID)?.clone();
    let page = (!clip.is_foreign()).then(|| clip.source_page());
    let scratch = master_add::paste_apart(&base, &clip, page).map_err(|problem| problem.into_engine(ID))?;
    let adding = Adding { cmd: ID, label: undo_label::PASTE_MASTER, target: &target, at };
    s.in_document(ID, &target.owner(), |s| match scratch.plain_masters() {
        Some(places) => {
            let sources: Vec<Source> = places.iter().map(|position| Source { doc: scratch.document().clone(), position: *position }).collect();
            copies_in_active(s, &sources, &adding)
        }
        None => made_of_shapes(s, &scratch, None, &adding)
            .map(|made| json!({ "stencil": target.id(), "added": [{ "id": made["id"], "name": made["name"] }] })),
    })
}

// ---------------------------------------------------------------------------------------------------------------------------------- move

/// Moves masters → `{stencil, moved, changed}`.
fn move_masters(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.move";
    let keys = masters::master_keys(p, ID)?;
    let to = place_of(Some(required_u32(p, "to", ID)?)).unwrap_or(usize::MAX);
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    s.in_document(ID, &target.owner(), |s| {
        let doc = s.document_or(ID)?;
        let listed = document_stencil::opened(doc);
        let places = keys.iter().map(|key| masters::position(&listed, key, ID, &target)).collect::<Result<Vec<usize>>>()?;
        let changed = s.edit_if(undo_label::MOVE_MASTER, |doc| {
            let changed = master_add::move_masters(doc, &places, to);
            Ok((changed, changed))
        })?;
        Ok(json!({ "stencil": target.id(), "moved": if changed { keys.len() } else { 0 }, "changed": changed }))
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/master_add/tests.rs"]
mod tests;
