//! A change to the list, as a window makes it and as it is merged into the file another window may have changed meanwhile.

use jiff::Timestamp;

/// A change to the list, as a window makes it and as it is merged into the file another window may have changed meanwhile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecentChange {
    /// The drawing at `path` was opened or saved at `at`: it is put at the top of the recent list.
    Add { path: String, at: Timestamp },
    /// Remove from list: the entry goes from the recent list and from the favourites.
    Remove { path: String },
    /// Clear non-favorite items: every entry that is not a favourite goes.
    Clear,
    /// Add to Favorites or Remove from Favorites.
    Favorite { path: String, on: bool, at: Timestamp },
}

impl RecentChange {
    /// The path of the drawing the change is about; a Clear is about none.
    pub(super) fn path(&self) -> Option<&str> {
        match self {
            RecentChange::Add { path, .. } | RecentChange::Remove { path } | RecentChange::Favorite { path, .. } => Some(path),
            RecentChange::Clear => None,
        }
    }
}
