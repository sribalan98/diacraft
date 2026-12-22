//! What a row's menu does.

/// What a row's menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAction {
    /// Opens the drawing, as a click on the row does.
    Open,
    /// Opens it as a new drawing with no file, "Copy of {name}".
    OpenCopy,
    /// Puts the path on the clipboard, as text.
    CopyPath,
    /// Marks it as a favourite.
    AddFavorite,
    /// Takes the mark away.
    RemoveFavorite,
    /// Takes the row off Recent and Favorites; the file stays.
    Remove,
    /// Asks, then takes every row that is not a favourite off the list.
    Clear,
    /// Asks, then moves the file to the system's bin (`system_bin.rs`).
    Delete,
}

impl RowAction {
    /// The menu row's words.
    pub const fn label(self) -> &'static str {
        match self {
            RowAction::Open => "Open",
            RowAction::OpenCopy => "Open a copy",
            RowAction::CopyPath => "Copy path to clipboard",
            RowAction::AddFavorite => "Add to Favorites",
            RowAction::RemoveFavorite => "Remove from Favorites",
            RowAction::Remove => "Remove from list",
            RowAction::Clear => "Clear non-favorite items",
            RowAction::Delete => "Delete file",
        }
    }

    /// The menu row's name in `ui.elements` (`recent.menu.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            RowAction::Open => "open",
            RowAction::OpenCopy => "openCopy",
            RowAction::CopyPath => "copyPath",
            RowAction::AddFavorite => "addFavorite",
            RowAction::RemoveFavorite => "removeFavorite",
            RowAction::Remove => "remove",
            RowAction::Clear => "clear",
            RowAction::Delete => "delete",
        }
    }
}
