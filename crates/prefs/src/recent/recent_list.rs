//! The list itself: entries newest first, with the rules of the module.

use std::path::Path;

use super::{FOLD_CASE, MAX_RECENT, RecentChange, RecentEntry, path_problem, same_path};

/// The most favourites the list holds and a file is read for.
pub const MAX_FAVORITES: usize = 100;

/// The list itself: entries newest first, with the rules of the module. No file, no clock: a value a store holds and a change edits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentList {
    pub(super) entries: Vec<RecentEntry>,
}

impl RecentList {
    /// Every entry, newest first: those on the recent list and the favourites that dropped off it.
    pub fn entries(&self) -> &[RecentEntry] {
        &self.entries
    }

    /// The entries on the recent list, newest first.
    pub fn recent(&self) -> impl Iterator<Item = &RecentEntry> {
        self.entries.iter().filter(|e| e.recent)
    }

    /// The favourites, by file name, ascending and with case ignored, then by path (observed).
    pub fn favorites(&self) -> impl Iterator<Item = &RecentEntry> {
        let mut favorites: Vec<&RecentEntry> = self.entries.iter().filter(|e| e.favorite).collect();
        favorites.sort_by_cached_key(|e| (name_text(&e.path).to_lowercase(), e.path.clone()));
        favorites.into_iter()
    }

    /// The entry of `path`, if there is one.
    pub fn find(&self, path: &str) -> Option<&RecentEntry> {
        self.entries.iter().find(|e| same_path(&e.path, path, FOLD_CASE))
    }

    pub(super) fn position(&self, path: &str, fold: bool) -> Option<usize> {
        self.entries.iter().position(|e| same_path(&e.path, path, fold))
    }

    /// Puts `entry` in its place by time: before the first entry that is not newer, so that one stored at the same time as another comes first.
    fn insert(&mut self, entry: RecentEntry) {
        let at = self.entries.iter().position(|e| e.at <= entry.at).unwrap_or(self.entries.len());
        self.entries.insert(at, entry);
    }

    /// Makes `change`, as the module says, keeping at most [`MAX_RECENT`] recent entries and [`MAX_FAVORITES`] favourites. A change that cannot be made (a path that is no
    /// entry, a favourite past the cap) changes nothing.
    pub fn apply(&mut self, change: &RecentChange) {
        self.apply_with(change, FOLD_CASE);
    }

    fn apply_with(&mut self, change: &RecentChange, fold: bool) {
        match change {
            RecentChange::Add { path, at } => {
                if path_problem(path).is_some() {
                    return;
                }
                let favorite = match self.position(path, fold) {
                    Some(i) => self.entries.remove(i).favorite,
                    None => false,
                };
                self.insert(RecentEntry { path: path.clone(), at: *at, recent: true, favorite });
            }
            RecentChange::Remove { path } => self.entries.retain(|e| !same_path(&e.path, path, fold)),
            RecentChange::Clear => self.entries.retain(|e| e.favorite),
            // A favourite past the cap changes nothing: the list another window made full meanwhile keeps its favourites.
            RecentChange::Favorite { path, on: true, .. } if self.full_of_favorites(path, fold) => {}
            RecentChange::Favorite { path, on, at } => match (self.position(path, fold), *on) {
                (Some(i), true) => {
                    if let Some(e) = self.entries.get_mut(i) {
                        e.favorite = true;
                    }
                }
                (Some(i), false) => {
                    if let Some(e) = self.entries.get_mut(i) {
                        e.favorite = false;
                    }
                }
                // Another window took it off the list meanwhile: it comes back as a favourite alone.
                (None, true) if path_problem(path).is_none() => {
                    self.insert(RecentEntry { path: path.clone(), at: *at, recent: false, favorite: true })
                }
                (None, _) => {}
            },
        }
        self.trim();
    }

    /// At most [`MAX_RECENT`] recent entries and [`MAX_FAVORITES`] favourites, the newest kept; an entry that is neither goes.
    pub(super) fn trim(&mut self) {
        let (mut recent, mut favorites) = (0_usize, 0_usize);
        for e in &mut self.entries {
            if e.recent {
                recent += 1;
                e.recent = recent <= MAX_RECENT;
            }
            if e.favorite {
                favorites += 1;
                e.favorite = favorites <= MAX_FAVORITES;
            }
        }
        self.entries.retain(|e| e.recent || e.favorite);
    }

    /// Whether `on` for `path` would take the favourites past [`MAX_FAVORITES`].
    pub fn favorites_full(&self, path: &str) -> bool {
        self.full_of_favorites(path, FOLD_CASE)
    }

    fn full_of_favorites(&self, path: &str, fold: bool) -> bool {
        self.position(path, fold).and_then(|i| self.entries.get(i)).is_none_or(|e| !e.favorite)
            && self.entries.iter().filter(|e| e.favorite).count() >= MAX_FAVORITES
    }
}

/// The file name of `path`, with its extension.
pub fn name_text(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
}
