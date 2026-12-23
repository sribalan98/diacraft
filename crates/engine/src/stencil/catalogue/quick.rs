//! Quick Shapes: the masters of each stencil above its divider, and the shapes the AutoConnect flyout offers from them.
//! The rules are in
//! `docs/commands/stencils.md`, "Quick Shapes".
//!
//! A built-in stencil with nothing set has its first [`DEFAULT_QUICK`] masters that are neither connectors nor hidden, or the ones its family names
//! (`StencilSpec::quick`); a stencil file has none. The groups are the drawing's data ([`Held`]), and a change is no undo step. A
//! built-in stencil is named by its id, a file by its name and a hash of its path (`place_key`), or its name alone in the browser, and a name the
//! data cannot hold as it is as `file_key` writes it. The data is at most [`MAX_DATA_BYTES`]: [`MAX_QUICK_STENCILS`] groups of
//! [`MAX_QUICK_PER_STENCIL`] keys of [`MAX_KEY_BYTES`]. Data past them is unreadable and kept as it is, and an add past them is refused in words. A
//! group is read with one lookup by id per master; [`Held::write`] reads its own text back before it touches the drawing ([`Problem::Unwritable`]).

mod held;
mod problem;

pub use held::{Held, MAX_QUICK_STENCILS};
pub use problem::Problem;

pub(crate) use held::{CHILD, held_attrs};
use std::borrow::Cow;
use std::path::Path;

use serde_json::{Value, json};

use crate::stencil::opened::{MasterEntry, OpenedStencil, OpenedStencils};
use crate::stencil::{MasterSpec, StencilSpec, builtin_stencil, find_master_in, find_stencil, master_json_in};

/// The masters a stencil has above its divider when nothing was set.
pub const DEFAULT_QUICK: usize = 4;
/// The masters the AutoConnect strip shows.
const OFFERED: usize = 4;
/// The most Quick Shapes one stencil holds.
pub const MAX_QUICK_PER_STENCIL: usize = 24;
/// The longest name of a stencil or a master the data holds, in bytes.
pub const MAX_KEY_BYTES: usize = 128;
/// The most bytes of data that are read.
pub const MAX_DATA_BYTES: usize = 64 * 1024;

/// The length of what [`place_key`] puts after the name: the `/` and 16 digits.
const PLACE_BYTES: usize = 17;

/// What the drawing's data says of a stencil's group: the stencil's key and its masters' keys, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    /// Whether the stencil is a built-in one (its key is its id) or a file (its key is the file's name).
    builtin: bool,
    stencil: String,
    masters: Vec<String>,
}

/// One master of a group, as the answers have it.
#[derive(Clone, Debug)]
pub struct Item {
    /// The master's key in its stencil: its id for a built-in one, its `ID` as text for a file's.
    pub key: String,
    pub one_d: bool,
    /// Whether the AutoConnect strip may offer it: no connector, no part of a structure, no master that no connector joins, and of a stencil that feeds the strip.
    pub feeds: bool,
    pub json: Value,
}

/// A stencil as a group is made from it: a built-in one or an opened file.
#[derive(Clone, Copy)]
pub(crate) enum View<'a> {
    Builtin(&'static StencilSpec),
    File(&'a OpenedStencil),
}

impl<'a> View<'a> {
    /// The stencil's id, as `stencil.list` has it.
    pub(crate) fn id(&self) -> &str {
        match self {
            View::Builtin(s) => s.id,
            View::File(s) => s.id(),
        }
    }

    pub(crate) fn name(&self) -> &str {
        match self {
            View::Builtin(s) => s.name,
            View::File(s) => s.name(),
        }
    }

    pub(crate) fn is_builtin(&self) -> bool {
        matches!(self, View::Builtin(_))
    }

    /// What the data names the stencil by: its id for a built-in one, and a file's name and place ([`place_key`]), or its name alone where it has no place, in a form the data's
    /// reader takes (`file_key`).
    fn key(&self) -> Cow<'_, str> {
        match self {
            View::Builtin(s) => Cow::Borrowed(s.id),
            View::File(s) => s.place().map_or_else(|| file_key(s.file_name()), |path| Cow::Owned(place_key(s.file_name(), path))),
        }
    }

    /// The name alone a file with a place is read by as well: the browser build, where a file has no place, keeps its group by that (the browser-to-desktop bridge).
    fn name_key(&self) -> Option<Cow<'_, str>> {
        match self {
            View::File(s) if s.place().is_some() => Some(file_key(s.file_name())),
            _ => None,
        }
    }

    /// The stencil `id` names among the built-in stencils and the open files, if there is one.
    pub(crate) fn find(opened: &'a OpenedStencils, id: &str) -> Option<View<'a>> {
        if let Some(file) = opened.get(id) {
            return Some(View::File(file));
        }
        find_stencil(id).map(View::Builtin)
    }

    /// The stencils whose Quick Shapes the window gathers: the built-in ones that are open, then the files, in the order the window lists them.
    pub(crate) fn open(opened: &'a OpenedStencils) -> Vec<View<'a>> {
        let mut views: Vec<View<'a>> = opened
            .open_builtins()
            .iter()
            .filter_map(|id| builtin_stencil(id).map(View::Builtin).or_else(|| opened.bundled_open(id).map(|s| View::File(s))))
            .collect();
        views.extend(opened.iter().filter(|s| s.bundled().is_none()).map(|s| View::File(s)));
        views
    }

    fn builtin_item(stencil: &StencilSpec, m: &MasterSpec) -> Item {
        Item { key: m.id.to_owned(), one_d: m.is_connector(), feeds: m.on_strip(), json: with_stencil(master_json_in(stencil, m), None) }
    }

    fn file_item(&self, e: &MasterEntry) -> Item {
        Item { key: e.id.to_string(), one_d: e.one_d, feeds: !e.one_d && !e.part, json: with_stencil(e.to_json(), Some(self.id())) }
    }

    /// The master `key` names in this stencil (its id, or a name an alias keeps for it), if there is one.
    fn item(&self, key: &str) -> Option<Item> {
        match self {
            View::Builtin(s) => s.listed().find(|m| m.id == key).or_else(|| find_master_in(s, key)).map(|m| View::builtin_item(s, m)),
            View::File(s) => {
                let entry = s.entry_by_id(key.parse::<u32>().ok()?).filter(|e| !e.hidden)?;
                Some(self.file_item(entry))
            }
        }
    }

    /// The master a person or a program means by `text` (an id, or a name in any case): its key.
    pub(crate) fn resolve(&self, text: &str) -> Option<String> {
        match self {
            View::Builtin(s) => find_master_in(s, text).map(|m| m.id.to_owned()),
            View::File(s) => s.find(text).filter(|e| !e.hidden).map(|e| e.id.to_string()),
        }
    }

    /// What a stencil has above its divider when nothing was set: a built-in one its first [`DEFAULT_QUICK`] masters that are not connectors, a stencil file none.
    fn default_group(&self) -> Vec<Item> {
        match self {
            View::Builtin(s) => match s.default_quick() {
                Some(ids) => ids
                    .iter()
                    .take(MAX_QUICK_PER_STENCIL)
                    .filter_map(|id| s.listed().find(|m| m.id == *id && !m.is_hidden()))
                    .map(|m| View::builtin_item(s, m))
                    .collect(),
                None => s.listed().filter(|m| !m.is_connector() && !m.is_hidden()).take(DEFAULT_QUICK).map(|m| View::builtin_item(s, m)).collect(),
            },
            View::File(_) => Vec::new(),
        }
    }

    /// The group of this stencil, and whether the drawing set it: the masters the data names that are there, in its order and each once (a former name and the present one are one
    /// master), or the default.
    pub(crate) fn group(&self, held: &Held) -> (Vec<Item>, bool) {
        let own = held.entry(self.is_builtin(), &self.key());
        match own.or_else(|| self.name_key().and_then(|key| held.entry(false, &key))) {
            Some(entry) => {
                let mut items: Vec<Item> = Vec::with_capacity(entry.masters.len());
                for item in entry.masters.iter().filter_map(|k| self.item(k)) {
                    if !items.iter().any(|known| known.key == item.key) {
                        items.push(item);
                    }
                }
                (items, true)
            }
            None => (self.default_group(), false),
        }
    }

    /// The names `held` of a group as the masters are named now, each once, for changing them: a former name a built-in stencil reads is the master's id; a name nothing holds,
    /// and every name of a file's group, stays as it is.
    fn present_names(&self, held: &[String]) -> Vec<String> {
        let mut names: Vec<String> = Vec::with_capacity(held.len());
        for name in held {
            let present = match self {
                View::Builtin(_) => self.item(name).map_or_else(|| name.clone(), |item| item.key),
                View::File(_) => name.clone(),
            };
            if !names.contains(&present) {
                names.push(present);
            }
        }
        names
    }

    /// The first [`OFFERED`] masters of the stencil's group that the strip may offer; **the first of the stencil that it may when the group has none**; none for a stencil that
    /// feeds the strip nothing, which [`offer_from`] passes over.
    fn offer(&self, held: &Held) -> Vec<Item> {
        let (group, _) = self.group(held);
        let offered: Vec<Item> = group.into_iter().filter(|i| i.feeds).take(OFFERED).collect();
        if offered.is_empty() { self.first_offered() } else { offered }
    }

    /// The first [`OFFERED`] masters of the stencil that the strip may offer and that are not hidden, in the stencil's own order: one pass that stops at the fourth.
    fn first_offered(&self) -> Vec<Item> {
        match self {
            View::Builtin(s) => s.listed().filter(|m| m.on_strip() && !m.is_hidden()).take(OFFERED).map(|m| View::builtin_item(s, m)).collect(),
            View::File(s) => s.entries().iter().filter(|e| !e.one_d && !e.part && !e.hidden).take(OFFERED).map(|e| self.file_item(e)).collect(),
        }
    }

    /// The keys the group names now, for changing: the data's, or the default's when nothing was set.
    fn keys(&self, held: &Held) -> Vec<String> {
        self.group(held).0.into_iter().map(|i| i.key).collect()
    }
}

/// Whether the data's reader takes `key` as a stencil's or a master's key.
fn valid_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= MAX_KEY_BYTES && !key.chars().any(char::is_control)
}

/// What the data names a stencil file by: its name where the reader takes it as it is, else the name with each control character as U+FFFD, cut at the last
/// character boundary at or before [`MAX_KEY_BYTES`], so that what is written always reads back. A name of 64 characters of three or four bytes each is past the limit. Names that
/// differ only past the cut, or only in which control characters they hold, share a group, as two files of one name do. An empty name stays empty, which [`valid_key`] refuses.
/// The walk stops when the key is full: a name of any length costs at most [`MAX_KEY_BYTES`] characters.
fn file_key(name: &str) -> Cow<'_, str> {
    cut_key(name, MAX_KEY_BYTES)
}

/// [`file_key`] cut to `most` bytes.
fn cut_key(name: &str, most: usize) -> Cow<'_, str> {
    if name.len() <= most && !name.chars().any(char::is_control) {
        return Cow::Borrowed(name);
    }
    let mut key = String::with_capacity(most);
    for ch in name.chars() {
        let ch = if ch.is_control() { char::REPLACEMENT_CHARACTER } else { ch };
        if key.len().saturating_add(ch.len_utf8()) > most {
            break;
        }
        key.push(ch);
    }
    Cow::Owned(key)
}

/// What the data names the stencil file `name` at `path` by: its name as [`file_key`] takes it, cut to leave room, a `/` (which no file's name holds) and a hash of the path (FNV-1a, 64
/// bits). Two files of one name in two folders are two stencils, and the drawing holds no text of a path.
fn place_key(name: &str, path: &Path) -> String {
    let head = cut_key(name, MAX_KEY_BYTES - PLACE_BYTES);
    let hash = path
        .to_string_lossy()
        .as_bytes()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3));
    format!("{head}/{hash:016x}")
}

/// `json` with the stencil it is of (`stencil`: the id) so that a window can drop it: a built-in stencil's master drops by its id alone, and a file's by its id and the stencil.
fn with_stencil(mut json: Value, file: Option<&str>) -> Value {
    if let (Some(id), Some(map)) = (file, json.as_object_mut()) {
        map.insert("stencil".to_owned(), json!(id));
    }
    json
}

/// The first [`OFFERED`] masters that the strip may offer of the groups of all the open stencils, in the order the window lists them: the strip of a Quick Shapes stencil that is
/// selected. None when no group holds one: [`first_offer`] then gives the strip its masters.
pub(crate) fn offer_gathered(opened: &OpenedStencils, held: &Held) -> Vec<(String, Item)> {
    let mut out: Vec<(String, Item)> = Vec::with_capacity(OFFERED);
    for view in View::open(opened) {
        for item in view.group(held).0.into_iter().filter(|i| i.feeds) {
            if out.len() >= OFFERED {
                return out;
            }
            out.push((view.id().to_owned(), item));
        }
    }
    out
}

/// Our rule where the specification is silent. The strip shows the first four shapes of the stencil that is selected
/// and that "not all stencils feed it (the Arrow Shapes stencil does not)", and no page says what the strip shows while such a stencil is selected. So: **a master feeds the strip** when it
/// is no connector, **no part of a structure** (a Swimlane or a Separator, whose drop is put in a list of lanes or phases, and a stencil file's master whose shape is typed `Container` or
/// `List`: `MasterEntry::part`; and a built-in master of the container role, a package or a subject: `MasterSpec::is_container`), **no built-in master that no connector joins** (a title or a key, which have no connection point) and of a stencil that feeds it (every built-in one but Arrow
/// Shapes, and every stencil file). Such masters stay Quick Shapes where they are (the group is
/// the person's), and the strip passes over them. **A stencil that feeds the strip nothing** (Arrow Shapes, Cross-Functional Flowchart Shapes, a file of parts) gives it what the first open
/// stencil that feeds it offers, in the order the window lists them: the default R3 names, "the stencil that follows the Quick Shapes stencil". → the stencil the masters are of, and them;
/// `view`'s own id and none when no open stencil feeds the strip.
pub(crate) fn offer_from(opened: &OpenedStencils, view: &View<'_>, held: &Held) -> (String, Vec<Item>) {
    let own = view.offer(held);
    if !own.is_empty() {
        return (view.id().to_owned(), own);
    }
    first_offer(opened, held).unwrap_or_else(|| (view.id().to_owned(), Vec::new()))
}

/// What the first open stencil that feeds the strip offers: its id and the masters. `None` when no open stencil feeds it.
pub(crate) fn first_offer(opened: &OpenedStencils, held: &Held) -> Option<(String, Vec<Item>)> {
    View::open(opened).into_iter().map(|v| (v.id().to_owned(), v.offer(held))).find(|(_, offered)| !offered.is_empty())
}

/// Puts the master `key` into the group of `view` at `at` (from 0; the end when `None`), moving it when it is there already. A master key the data cannot hold is refused.
pub(crate) fn add(held: &mut Held, view: &View<'_>, key: &str, at: Option<usize>) -> Result<(), Problem> {
    if !valid_key(key) {
        return Err(Problem::BadKey);
    }
    let current = view.keys(held);
    let entry = held.entry_mut(view.is_builtin(), &view.key(), current)?;
    let mut keys: Vec<String> = view.present_names(&entry.masters).into_iter().filter(|k| k != key).collect();
    if keys.len() >= MAX_QUICK_PER_STENCIL {
        return Err(Problem::TooMany);
    }
    let place = at.unwrap_or(keys.len()).min(keys.len());
    keys.insert(place, key.to_owned());
    entry.masters = keys;
    Ok(())
}

/// Takes the master `key` out of the group of `view`: whether it was in it. A key the data cannot hold, the master's or the stencil's, is refused.
pub(crate) fn remove(held: &mut Held, view: &View<'_>, key: &str) -> Result<bool, Problem> {
    let stencil = view.key();
    if !valid_key(key) || !valid_key(&stencil) {
        return Err(Problem::BadKey);
    }
    let current = view.keys(held);
    if !current.iter().any(|k| k == key) {
        return Ok(false);
    }
    let entry = held.entry_mut(view.is_builtin(), &stencil, current)?;
    entry.masters = view.present_names(&entry.masters);
    entry.masters.retain(|k| k != key);
    Ok(true)
}

/// Gives the stencil its own group back (Reset Stencil): whether what the drawing holds changed. Where the drawing still holds a group by a file's name alone, which this file
/// would show, an empty group of the file's own hides it, and other files of the name keep it; with no room for one more group the one kept by the name goes.
pub(crate) fn reset(held: &mut Held, view: &View<'_>) -> bool {
    let before = held.clone();
    let key = view.key();
    if let Some(by_name) = view.name_key()
        && held.entry(false, &by_name).is_some()
    {
        match held.entry_mut(false, &key, Vec::new()) {
            Ok(own) => own.masters.clear(),
            Err(_) => held.entries.retain(|e| e.builtin || (e.stencil != *by_name && e.stencil != *key)),
        }
    } else {
        held.entries.retain(|e| !(e.builtin == view.is_builtin() && e.stencil == *key));
    }
    *held != before
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/catalogue/quick/tests.rs"]
mod tests;
