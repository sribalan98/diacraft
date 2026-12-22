//! `master.rename` and `master.delete`: the commands of a master list, and the one function that says which masters a command's `stencil` names.
//!
//! A `stencil` left out, or `document`, names the drawing's own masters, which are always open for editing. A stencil that is open for editing names its masters
//! too (`stencil.new`, `stencil.edit`): the command runs in the stencil's document and the listing of the stencil is made again after it. Any other stencil is refused in words, a stencil
//! file that is open to read only and a stencil that comes with DiaCraft alike. **And -3.** A name is 1 to 255 characters with no control character, and another master of the list may not hold
//! it in any case. A rename writes `Name`, and `NameU` too where the two were equal and no `USE` of the drawing finds the master by it. **To -6.** A master that nothing uses goes,
//! with its part, and a master in use is refused with what uses it. One master that is refused refuses the call.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Master, RawAttrs};
use serde_json::{Value, json};

use crate::cmd::{CommandSpec, has_document, optional_text, required_text};
use crate::error::{Result, bad, failed, shown};
use crate::session::DocId;
use crate::stencil::document_stencil::{self, Uses};
use crate::{Session, stencil, undo_label};

/// The most characters of a master's name.
const MAX_NAME_CHARS: usize = 255;

/// The most masters one call names.
const MAX_MASTERS_PER_CALL: usize = 256;

/// The longest name another master may hold and still be the same name in another case, in bytes. A name past it is not looked at.
const MAX_COMPARED_BYTES: usize = 4_096;

/// The words of a name that breaks the rule of [`check_name`].
const NAME_RULE: &str = "A master's name is 1 to 255 characters, with no control character.";

/// Which masters a command acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// The drawing's own masters: the Document Stencil.
    Drawing,
    /// The masters of the stencil open for editing with this id (`stencil:<id>` among the documents).
    Stencil(String),
}

/// What a rename does to the `NameU` of a master.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::cmd) enum Universal {
    /// `NameU` follows the new name when it equalled `Name`.
    Follow,
    /// `NameU` stays as it is.
    Keep,
    /// The master has no `NameU` and a `USE` finds it by its `Name`: the old `Name` becomes its `NameU`, which the `USE` finds it by from then on.
    Give(Arc<str>),
}

impl Target {
    /// The id the answer of a command gives for the stencil.
    pub(in crate::cmd) fn id(&self) -> &str {
        match self {
            Target::Drawing => document_stencil::ID,
            Target::Stencil(id) => id,
        }
    }

    /// The document whose masters these are.
    pub(in crate::cmd) fn owner(&self) -> DocId {
        match self {
            Target::Drawing => DocId::Drawing,
            Target::Stencil(id) => DocId::Stencil(id.clone()),
        }
    }

    /// The list of masters, as the words of a refusal name it.
    fn list_words(&self) -> String {
        match self {
            Target::Drawing => format!("the {}", document_stencil::TITLE),
            Target::Stencil(_) => "this stencil".to_owned(),
        }
    }

    /// Where a master is used, as the words of a refusal name it.
    fn used_in(&self) -> &'static str {
        match self {
            Target::Drawing => "this drawing",
            Target::Stencil(_) => "this stencil",
        }
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "master.rename",
            "Rename Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil whose master is renamed. It is `document` or left out for the drawing's own masters (the Document Stencil), which are always open for editing. It may also be a \
             stencil open for editing (stencil.new, stencil.edit), and no other stencil; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master; name: text. \
             The name it takes, 1 to 255 characters with no control character, which no other master of the stencil holds in any case. Name is written, and NameU too where the two were equal, in one undo step named Rename \
             Master. NameU is left when a USE in the drawing finds the master by NameU, or a formula reads an instance of it that has no name of its own by its stem and ID (Disc.7!). Instances keep their own names",
            has_document,
            rename
        ),
        cmd!(
            "master.delete",
            "Delete Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil whose masters go, as master.rename takes it; masters: array of the masters to delete, 1 to 256, each \
             the master's id (a whole number or its text) or its name. A master is refused, with what uses it, when a shape uses it as an instance or a data \
             graphic uses it. So is one that a formula names by USE in a shape, a style, a page or another master (a pattern, a line end or a colour set). One that \
             is refused refuses the call, and nothing is deleted. The masters go in one undo step named Delete Master, and undo brings them back with their ids",
            has_document,
            delete
        ),
    ]
}

/// The refusal words of a stencil that comes with DiaCraft, built in or bundled, or `None` for any other id: it is changed through a copy of it.
pub(crate) fn shipped_words(id: &str) -> Option<String> {
    let title = stencil::named_stencil(id).map(|spec| spec.name).or_else(|| stencil::bundled_rows::find(id).map(|row| row.title))?;
    Some(format!("{} comes with DiaCraft and cannot be changed: Save As makes a copy you can edit", shown(title)))
}

/// The masters the `stencil` of a master command names, or the refusal in words. It is the one place that decides which stencils a master command may change.
pub(crate) fn resolve(s: &Session, named: Option<&str>, cmd: &str) -> Result<Target> {
    let Some(id) = named else { return Ok(Target::Drawing) };
    if id == document_stencil::ID {
        return Ok(Target::Drawing);
    }
    // A stencil that comes with DiaCraft, built in or bundled, is changed through a copy of it.
    if let Some(words) = shipped_words(id) {
        return Err(failed(cmd, words));
    }
    if DocId::is_stencil_id(id) && s.side_is_open(&DocId::Stencil(id.to_owned())) {
        return Ok(Target::Stencil(id.to_owned()));
    }
    match s.stencils().get(id) {
        Some(file) => Err(failed(cmd, format!("{} is not open for editing: choose Edit Stencil on its title first", shown(file.name())))),
        None => Err(bad(cmd, format!("no stencil `{}` is open (see stencil.list)", shown(id)))),
    }
}

/// Whether `name` is a master's name: 1 to 255 characters, with no control character, and not only white space. The words say what the rule is.
pub(crate) fn check_name(name: &str) -> std::result::Result<(), &'static str> {
    // A name of more bytes than the longest one can hold in characters is refused without a pass over it.
    if name.len() > MAX_NAME_CHARS.saturating_mul(4) {
        return Err(NAME_RULE);
    }
    let chars = name.chars().count();
    if chars == 0 || chars > MAX_NAME_CHARS || name.chars().any(char::is_control) || name.trim().is_empty() {
        return Err(NAME_RULE);
    }
    Ok(())
}

/// The master `key` names in `listed`, the listing of the masters of `target`, as a position in `Document::masters`: its `ID` or its name, a hidden master too.
pub(in crate::cmd) fn position(listed: &stencil::OpenedStencil, key: &str, cmd: &str, target: &Target) -> Result<usize> {
    let found = listed.find(key).map(|entry| entry.position);
    found.ok_or_else(|| bad(cmd, format!("no master `{}` in {} (see stencil.list)", shown(key), target.list_words())))
}

/// The first of a master's `Name` and `NameU` that is not blank.
pub(in crate::cmd) fn first_name(master: &Master) -> Option<&str> {
    [master.name.as_deref(), master.name_u.as_deref()].into_iter().flatten().map(str::trim).find(|n| !n.is_empty())
}

/// A master's name for words: its `Name`, else its `NameU`, else its `ID`.
pub(in crate::cmd) fn named(master: &Master) -> String {
    shown(&first_name(master).map_or_else(|| format!("Master {}", master.id), str::to_owned))
}

/// `wanted` when no master of `doc` holds it, else the first of `wanted.1`, `wanted.2` and so on that none does, as `Name` or `NameU`, in any case.
pub(in crate::cmd) fn apart(doc: &Document, wanted: &str) -> String {
    let last = doc.masters.len().saturating_mul(2).saturating_add(1);
    let held = held_names(doc, usize::MAX, format!("{wanted}.{last}").to_lowercase().len());
    if !held.contains(&wanted.to_lowercase()) {
        return wanted.to_owned();
    }
    (1..=last).map(|k| format!("{wanted}.{k}")).find(|name| !held.contains(&name.to_lowercase())).unwrap_or_else(|| format!("{wanted}.{last}"))
}

// ---------------------------------------------------------------------------------------------------------------------------------------- rename

/// Renames the master → `{stencil, id, name, was}`.
fn rename(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.rename";
    let key = crate::cmd::stencils::master_key(p, ID)?;
    let name = required_text(p, "name", ID)?;
    let target = resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    s.in_document(ID, &target.owner(), |s| rename_in_active(s, &key, name, &target))
}

/// Renames the master in the active document, the drawing or a stencil open for editing.
fn rename_in_active(s: &mut Session, key: &str, name: &str, target: &Target) -> Result<Value> {
    const ID: &str = "master.rename";
    check_name(name).map_err(|rule| bad(ID, rule))?;
    let doc = s.document_or(ID)?;
    let at = position(&document_stencil::opened(doc), key, ID, target)?;
    refuse_if_open(s, doc, at, target, ID)?;
    if taken(doc, at, name) {
        return Err(bad(ID, format!("{} is taken in this stencil", shown(name))));
    }
    let universal = universal_for(doc, at, ID)?;
    s.edit_if(undo_label::RENAME_MASTER, |doc| {
        let slot = doc.masters.get_mut(at).ok_or_else(|| failed(ID, "the master is no longer there"))?;
        let master = Arc::make_mut(slot);
        let was = named(master);
        let id = master.id;
        let changed = write_name(master, name, &universal);
        Ok((json!({ "stencil": target.id(), "id": id, "name": name, "was": was }), changed))
    })
}

/// Refuses the master at `at` when a master window of it is open: the window would put its copy back over a new name, or over nothing, and its tab is named for the master.
pub(in crate::cmd) fn refuse_if_open(s: &Session, doc: &Document, at: usize, target: &Target, cmd: &str) -> Result<()> {
    let Some(master) = doc.masters.get(at) else { return Ok(()) };
    if s.master_window_of(&target.owner(), master.id).is_some() {
        return Err(failed(cmd, format!("{} is open in a master window: close the window first.", named(master))));
    }
    Ok(())
}

/// Whether another master than the one at `at` holds `name`, as its `Name` or its `NameU`, in any case.
pub(in crate::cmd) fn taken(doc: &Document, at: usize, name: &str) -> bool {
    let wanted = name.to_lowercase();
    doc.masters.iter().enumerate().filter(|(k, _)| *k != at).any(|(_, other)| {
        [other.name.as_deref(), other.name_u.as_deref()]
            .into_iter()
            .flatten()
            .any(|held| held.len() <= MAX_COMPARED_BYTES && held.to_lowercase() == wanted)
    })
}

/// The names that masters other than the one at `at` hold, as `Name` or `NameU`, in lower case, as [`taken`] compares them, and no longer than `longest` bytes: read once for a call that tries
/// many names, so that each name tried is one lookup and not a read of every master.
pub(in crate::cmd) fn held_names(doc: &Document, at: usize, longest: usize) -> HashSet<String> {
    doc.masters
        .iter()
        .enumerate()
        .filter(|(k, _)| *k != at)
        .flat_map(|(_, other)| [other.name.as_deref(), other.name_u.as_deref()])
        .flatten()
        .filter(|held| held.len() <= MAX_COMPARED_BYTES)
        .map(str::to_lowercase)
        .filter(|held| held.len() <= longest)
        .collect()
}

/// What the rename of the master at `at` does to its `NameU`, or the words that refuse the rename.
///
/// The `NameU` stays when the two names are equal and a `USE` in the drawing finds the master by `NameU` (a custom fill, line, line end or colour set), or a formula reads an instance of it that
/// has no name of its own by the stem of that name (`Disc.7!`), or the drawing is too large to say. A `USE` finds a master by its `Name` when no `NameU` of that
/// name is there (`MasterNames::find`): a master with no `NameU` is then given its old `Name` as `NameU`, so that the `USE` goes on finding it, unless another master holds that name; a master
/// with another `NameU` cannot keep that `USE` and is refused, since its `NameU` is the name other drawings find it by.
pub(in crate::cmd) fn universal_for(doc: &Document, at: usize, cmd: &str) -> Result<Universal> {
    let Some(master) = doc.masters.get(at) else { return Ok(Universal::Follow) };
    let uses = Uses::scan(doc);
    if uses.is_found_by_name_alone(master.id) {
        let words = |end: &str| failed(cmd, format!("{} is found by name by a USE in a cell of this drawing, {end}", named(master)));
        return match (&master.name, &master.name_u) {
            (Some(old), None) if taken(doc, at, old) => Err(words("and another master holds that name too: nothing was renamed.")),
            (Some(old), None) => Ok(Universal::Give(Arc::clone(old))),
            (_, Some(universal)) if master.name != master.name_u => {
                Err(words(&format!("and it has another universal name: change that USE to name {}, then rename it.", shown(universal))))
            }
            _ => Ok(Universal::Follow),
        };
    }
    let stays = master.name == master.name_u && (uses.is_cut() || uses.is_named_by_universal_name(master.id) || uses.is_read_by_stem(master));
    Ok(if stays { Universal::Keep } else { Universal::Follow })
}

/// Writes the name: `Name`, `NameU` where it equalled `Name` and `universal` does not keep it, or the old `Name` where `universal` gives it, `IsCustomName` 1 and
/// `IsCustomNameU` 1 where `NameU` changed. → whether anything changed.
pub(in crate::cmd) fn write_name(master: &mut Master, name: &str, universal: &Universal) -> bool {
    let was = (master.name.clone(), master.name_u.clone(), master.raw.clone());
    let both = master.name == master.name_u && *universal != Universal::Keep;
    if let Universal::Give(old) = universal {
        master.name_u = Some(Arc::clone(old));
    }
    master.name = Some(Arc::from(name));
    if both {
        master.name_u.clone_from(&master.name);
    }
    set_raw(&mut master.raw, "IsCustomName", "1");
    if master.name_u != was.1 {
        set_raw(&mut master.raw, "IsCustomNameU", "1");
    }
    (master.name.clone(), master.name_u.clone(), master.raw.clone()) != was
}

/// Gives the attribute `name` the text `value`, at its place when it is there and after the others when not.
pub(in crate::cmd) fn set_raw(raw: &mut RawAttrs, name: &str, value: &str) {
    if raw.get(name) == Some(value) {
        return;
    }
    let mut pairs: Vec<(String, String)> = raw.iter().map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
    match pairs.iter_mut().find(|(n, _)| n == name) {
        Some(pair) => pair.1 = value.to_owned(),
        None => pairs.push((name.to_owned(), value.to_owned())),
    }
    *raw = RawAttrs::from_pairs(pairs);
}

// ---------------------------------------------------------------------------------------------------------------------------------------- delete

/// Deletes the masters → `{stencil, deleted: [{id, name}]}`.
fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.delete";
    let keys = master_keys(p, ID)?;
    let target = resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    s.in_document(ID, &target.owner(), |s| delete_in_active(s, &keys, &target, undo_label::DELETE_MASTER))
}

/// The masters a call names: 1 to 256, each an `ID` or a name.
pub(in crate::cmd) fn master_keys(p: &Value, cmd: &str) -> Result<Vec<String>> {
    const SHAPE: &str = "`masters` must be an array of masters, each the id (a whole number) or the name (text) of one";
    let Some(Value::Array(items)) = p.get("masters") else { return Err(bad(cmd, SHAPE)) };
    if items.is_empty() {
        return Err(bad(cmd, "`masters` must name at least one master"));
    }
    if items.len() > MAX_MASTERS_PER_CALL {
        return Err(bad(cmd, "One call takes at most 256 masters."));
    }
    items
        .iter()
        .map(|item| match item {
            Value::String(text) => Ok(text.clone()),
            Value::Number(n) if n.is_u64() => Ok(n.to_string()),
            _ => Err(bad(cmd, SHAPE)),
        })
        .collect()
}

/// Deletes the masters from the active document, the drawing or a stencil open for editing, in one undo step named `label`.
pub(in crate::cmd) fn delete_in_active(s: &mut Session, keys: &[String], target: &Target, label: &str) -> Result<Value> {
    const ID: &str = "master.delete";
    let doc = s.document_or(ID)?;
    let listed = document_stencil::opened(doc);
    let mut at: Vec<usize> = Vec::with_capacity(keys.len());
    for key in keys {
        let found = position(&listed, key, ID, target)?;
        refuse_if_open(s, doc, found, target, ID)?;
        if !at.contains(&found) {
            at.push(found);
        }
    }
    refuse_if_used(doc, &at, target)?;
    let gone: Vec<Value> = at.iter().filter_map(|k| doc.masters.get(*k)).map(|m| json!({ "id": m.id, "name": named(m) })).collect();
    at.sort_unstable_by(|a, b| b.cmp(a));
    s.edit(label, |doc| {
        for k in &at {
            doc.masters.remove(*k).ok_or_else(|| failed(ID, "the master is no longer there"))?;
        }
        Ok(())
    })?;
    Ok(json!({ "stencil": target.id(), "deleted": gone }))
}

/// Refuses the masters at `at` when anything uses one of them, in the words of the first, with the count of what uses it.
fn refuse_if_used(doc: &Document, at: &[usize], target: &Target) -> Result<()> {
    const ID: &str = "master.delete";
    let uses = Uses::scan(doc);
    if uses.is_cut() {
        return Err(failed(ID, format!("{} is too large to check whether a master is used: nothing was deleted.", capital(target.used_in()))));
    }
    let first = at.iter().filter_map(|k| doc.masters.get(*k)).find_map(|master| uses.of(master.id).map(|used| (master, used)));
    if let Some((master, used)) = first {
        let end = if used.shapes > 0 { "delete them first" } else { "change them first" };
        return Err(failed(ID, format!("{} is used by {} in {}: {end}", named(master), users(used), target.used_in())));
    }
    Ok(())
}

/// `text` with its first letter a capital.
fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// Who uses a master, in words: `12 shapes`, `1 shape and 2 styles`, `1 page`, `2 shapes, 1 style and a data graphic`.
fn users(used: document_stencil::Use) -> String {
    let count = |n: usize, one: &str, many: &str| match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        _ => Some(format!("{n} {many}")),
    };
    let parts = [
        count(used.shapes, "shape", "shapes"),
        count(used.styles, "style", "styles"),
        count(used.pages, "page", "pages"),
        count(used.masters, "master", "masters"),
        count(used.document, "document sheet", "document sheets"),
        count(used.graphics, "data graphic", "data graphics"),
    ];
    let mut parts: Vec<String> = parts.into_iter().flatten().collect();
    match parts.pop() {
        Some(last) if parts.is_empty() => last,
        Some(last) => format!("{} and {last}", parts.join(", ")),
        None => String::new(),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/masters/tests.rs"]
mod tests;
