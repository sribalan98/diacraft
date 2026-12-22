//! One side's manifest rows (each full path, and the media type it states, `None` for none) and the names of its entries and the folders they stand under.

use super::Scopes;
use crate::ns::MANIFEST;
use diacraft_container::canon::Entry;
use diacraft_container::xml::{El, Node};
use std::collections::{HashMap, HashSet};

/// One side's manifest rows (each full path, and the media type it states, `None` for none) and the names of its entries and the folders they stand under.
pub(super) struct Side<'e> {
    pub(super) rows: HashMap<String, Option<String>>,
    pub(super) names: HashSet<&'e str>,
    folders: HashSet<&'e str>,
}

impl<'e> Side<'e> {
    pub(super) fn of(root: &El, entries: &[Entry<'e>]) -> Side<'e> {
        Side { rows: rows_of(root), names: entries.iter().map(|e| e.name).collect(), folders: folders_of(entries) }
    }

    /// The paths of the rows of this side that name nothing ([`derived_rows`]), given the other side.
    pub(super) fn derived(&self, other: &Side<'_>) -> HashSet<String> {
        let plain = |path: &str, media: &Option<String>| {
            path.ends_with('/')
                && self.folders.contains(path)
                && match media {
                    None => true,
                    Some(media) => media.is_empty(),
                }
        };
        self.rows
            .iter()
            .filter(|(path, _)| !other.rows.contains_key(path.as_str()))
            .filter(|(path, media)| (self.names.contains(path.as_str()) && !other.names.contains(path.as_str())) || plain(path, media))
            .map(|(path, _)| path.clone())
            .collect()
    }
}

/// The rows of a manifest: each full path and the media type it states (`None` when it states none), in the manifest's namespace, whatever prefix binds it. A path two rows hold is held
/// once, and the first row's type is the one: the package layer reads the first.
fn rows_of(root: &El) -> HashMap<String, Option<String>> {
    let mut scopes = Scopes::default();
    scopes.enter_all(root);
    let mut rows = HashMap::new();
    for node in &root.children {
        let Node::El(row) = node else { continue };
        if scopes.element(&row.name) != (MANIFEST, "file-entry") {
            continue;
        }
        let attr = |local: &str| row.attrs.iter().find(|(k, _)| scopes.attribute(k) == (MANIFEST, local)).map(|(_, v)| v.clone());
        if let Some(path) = attr("full-path") {
            rows.entry(path).or_insert_with(|| attr("media-type"));
        }
    }
    rows
}

/// The folders that an entry of `entries` stands under, each with its trailing slash (`Pictures/` for `Pictures/a.png`).
fn folders_of<'p>(entries: &[Entry<'p>]) -> HashSet<&'p str> {
    let mut folders = HashSet::new();
    for entry in entries {
        for (at, _) in entry.name.match_indices('/') {
            // A folder is one that the entry stands under: the entry itself, a folder's own entry, is not.
            if at + 1 < entry.name.len()
                && let Some(folder) = entry.name.get(..=at)
            {
                folders.insert(folder);
            }
        }
    }
    folders
}
