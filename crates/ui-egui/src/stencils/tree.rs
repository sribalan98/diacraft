//! The folders of More Shapes as the window reads them (`stencil.list`'s `category_path`, the engine's `crates/engine/src/stencil/model/tree.rs`) and the tree it makes of them.
//!
//! **The window knows no folder and no stencil by name**: a folder is its id, and its name is what the row says. The tree is made of the stencils the list names, open and available, **from
//! the stencils alone**: no master is read, listed or made (a test counts it over six thousand). A folder with no stencil that has a master to see is not made, so none is empty. A stencil that
//! names no folder (a list a test or another app gave) is listed on its own, as it was before.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value;

use super::{AvailableStencil, StencilInfo, text};

/// The most folders a stencil stands under (the engine's own limit): a longer path is cut there.
pub const MAX_DEPTH: usize = diacraft_engine::stencil::MAX_FOLDER_DEPTH;
/// The most other paths of one stencil the menu files it under.
pub(crate) const MAX_ALSO: usize = 8;

/// One folder of a stencil's path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderRef {
    /// A stable id: what a folder is, whatever its name says.
    pub id: String,
    pub name: String,
    /// Stands after the folders beside it, which are in alphabetical order.
    pub last: bool,
}

/// A stencil the menu offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offered<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub open: bool,
}

/// A folder of the tree: the folders inside it (in alphabetical order, the ones that stand last after them) and then its stencils (the open ones first, each in the engine's order).
#[derive(Debug, PartialEq, Eq)]
pub struct Folder<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub folders: Vec<Folder<'a>>,
    pub stencils: Vec<Offered<'a>>,
    /// A stencil under it, at any depth, is open: its row carries the mark.
    pub holds_open: bool,
}

/// What More Shapes lists: the categories, and the stencils of a list that names no folder.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tree<'a> {
    pub categories: Vec<Folder<'a>>,
    pub unfiled: Vec<Offered<'a>>,
    /// The ids of the stencils in the order they were filed, each once: the order `build_kept` keeps while More Shapes stays open after a choice.
    pub order: Vec<&'a str>,
}

#[derive(Default)]
struct Making<'a> {
    name: &'a str,
    last: bool,
    folders: BTreeMap<&'a str, Making<'a>>,
    stencils: Vec<Offered<'a>>,
}

impl<'a> Making<'a> {
    /// The folders of `folders`, sorted: alphabetically by name, the ones that stand last after the rest, and by id where two names are the same.
    fn sorted(folders: BTreeMap<&'a str, Making<'a>>) -> Vec<Folder<'a>> {
        let mut sorted: Vec<(&'a str, Making<'a>)> = folders.into_iter().collect();
        sorted.sort_by_cached_key(|(id, making)| (making.last, making.name.to_lowercase(), *id));
        sorted
            .into_iter()
            .map(|(id, making)| {
                let folders = Making::sorted(making.folders);
                let holds_open = making.stencils.iter().any(|s| s.open) || folders.iter().any(|f| f.holds_open);
                Folder { id, name: making.name, folders, stencils: making.stencils, holds_open }
            })
            .collect()
    }
}

/// The folders of an entry of the list, from the category down: its `category_path`, at most [`MAX_DEPTH`] folders and only up to the first that has no id or no name; and for a list that
/// names none, its `category` as one folder (the list as it was before the folders).
pub fn path_of(entry: &Value) -> Vec<FolderRef> {
    let mut path = entry.get("category_path").and_then(Value::as_array).map(|folders| folders_of(folders)).unwrap_or_default();
    if path.is_empty()
        && let Some(category) = text(entry, "category")
    {
        path.push(FolderRef { id: category.clone(), name: category, last: false });
    }
    path
}

/// The folders of `folders`, from the category down: at most [`MAX_DEPTH`] folders and only up to the first that has no id or no name.
fn folders_of(folders: &[Value]) -> Vec<FolderRef> {
    let mut path = Vec::new();
    for folder in folders.iter().take(MAX_DEPTH) {
        let (Some(id), Some(name)) = (text(folder, "id"), text(folder, "name")) else { break };
        path.push(FolderRef { id, name, last: folder.get("last").and_then(Value::as_bool) == Some(true) });
    }
    path
}

/// The paths of the folders an entry of the list stands in besides `category_path` (`also_paths`), each read as [`path_of`] reads one, at most [`MAX_ALSO`] of them; a
/// path with no folder to name is left out.
pub(crate) fn also_of(entry: &Value) -> Vec<Vec<FolderRef>> {
    let Some(paths) = entry.get("also_paths").and_then(Value::as_array) else { return Vec::new() };
    paths.iter().take(MAX_ALSO).map(|path| path.as_array().map(|folders| folders_of(folders)).unwrap_or_default()).filter(|p| !p.is_empty()).collect()
}

/// Whether two paths lead to the same folder: the same ids in order.
fn same_folders(a: &[FolderRef], b: &[FolderRef]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.id == b.id)
}

/// Files `offered` under `path`, making the folders it needs; the first name a folder is given is its name.
fn file<'a>(root: &mut Making<'a>, path: &'a [FolderRef], offered: Offered<'a>) {
    let mut here = root;
    for folder in path.iter().take(MAX_DEPTH) {
        here = here.folders.entry(folder.id.as_str()).or_insert_with(|| Making { name: &folder.name, last: folder.last, ..Making::default() });
    }
    here.stencils.push(offered);
}

/// The tree of the built-in stencils: the open ones first, then the available ones, each in the engine's order. A stencil is read once (the first entry of its id), and listed in each of its
/// folders once (its `category_path` and its `also_paths`): the same stencil by any of them. One with no master to see is in no folder, and so makes none; one with no path stays in
/// [`Tree::unfiled`].
pub fn build<'a>(stencils: &'a [StencilInfo], available: &'a [AvailableStencil]) -> Tree<'a> {
    build_kept(stencils, available, None)
}

/// The tree [`build`] makes, with the stencils taken in the order `kept` names them (a [`Tree::order`] made before): a menu that stays open after a choice keeps each row in its place,
/// whether its stencil opened or closed since. A stencil `kept` does not name comes after the ones it names, in the engine's order. `None` is [`build`]'s order.
pub(crate) fn build_kept<'a>(stencils: &'a [StencilInfo], available: &'a [AvailableStencil], kept: Option<&[String]>) -> Tree<'a> {
    let open = stencils.iter().filter(|s| s.builtin && !s.is_gathered()).map(|s| {
        let offered = Offered { id: &s.id, name: &s.name, open: true };
        (offered, s.folders.as_slice(), s.also.as_slice(), !s.masters.is_empty())
    });
    let closed = available.iter().map(|a| {
        let offered = Offered { id: &a.id, name: &a.name, open: false };
        (offered, a.folders.as_slice(), a.also.as_slice(), a.masters > 0)
    });
    let mut entries: Vec<_> = open.chain(closed).collect();
    if let Some(kept) = kept {
        // The first place an id has in `kept` is its place; the sort is stable, so an id listed open and closed keeps its open entry first.
        let mut place: HashMap<&str, usize> = HashMap::with_capacity(kept.len());
        for (at, id) in kept.iter().enumerate() {
            place.entry(id.as_str()).or_insert(at);
        }
        entries.sort_by_key(|(offered, ..)| place.get(offered.id).copied().unwrap_or(usize::MAX));
    }
    let mut root = Making::default();
    let mut unfiled = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut order = Vec::new();
    for (offered, path, also, to_see) in entries {
        if !seen.insert(offered.id) {
            continue;
        }
        order.push(offered.id);
        if path.is_empty() {
            unfiled.push(offered);
        } else if to_see {
            // The folders it stands in, each once: a path named twice lists it once.
            let mut filed: Vec<&[FolderRef]> = vec![path];
            file(&mut root, path, offered);
            for other in also {
                if !filed.iter().any(|seen| same_folders(seen, other)) {
                    filed.push(other);
                    file(&mut root, other, offered);
                }
            }
        }
    }
    Tree { categories: Making::sorted(root.folders), unfiled, order }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/tree/tests.rs"]
mod tests;
