//! A data set's settings.

use super::LinkReplace;
use std::sync::Arc;

/// `Options` bit: the data set is not shown in the External Data window and takes no part in a refresh.
pub const OPTION_NOT_IN_WINDOW: u32 = 1;

/// `Options` bit: the data set is not listed in Refresh Data.
pub(crate) const OPTION_NOT_IN_REFRESH_LIST: u32 = 2;

/// `Options` bit: Configure Refresh cannot change the key or the overwrite box.
pub const OPTION_KEY_FIXED: u32 = 4;

/// `Options` bit: links are not copied with a copied shape.
pub const OPTION_NO_COPIED_LINKS: u32 = 16;

/// A data set's settings. The defaults are what an import writes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Refresh every this many minutes; 0 for never.
    pub interval: u32,
    /// A refresh overwrites values a person typed ("Overwrite user changes to shape data").
    pub overwrite: bool,
    /// The Refresh Conflicts pane is not shown. Nothing in the window sets it; it is kept from a file.
    pub no_conflict_window: bool,
    pub replace_links: LinkReplace,
    /// The `Options` bits ([`OPTION_NOT_IN_WINDOW`] and those after it), kept from a file; 0 for an import.
    pub options: u32,
    /// When the data set was last imported or refreshed, as `YYYY-MM-DDThh:mm:ss`.
    pub time_refreshed: Option<Arc<str>>,
}

impl Settings {
    /// Whether the window shows the data set (`Options` bit 1).
    pub fn shown_in_window(&self) -> bool {
        self.options & OPTION_NOT_IN_WINDOW == 0
    }

    /// Whether a refresh reads the data set: bit 1 takes it out of a refresh too.
    pub fn refreshes(&self) -> bool {
        self.options & OPTION_NOT_IN_WINDOW == 0
    }

    /// Whether Refresh Data lists the data set (bits 1 and 2).
    pub fn listed_in_refresh(&self) -> bool {
        self.options & (OPTION_NOT_IN_WINDOW | OPTION_NOT_IN_REFRESH_LIST) == 0
    }

    /// Whether Configure Refresh can change the key and the overwrite box (bit 4).
    pub fn key_can_change(&self) -> bool {
        self.options & OPTION_KEY_FIXED == 0
    }

    /// Whether a copy of a linked shape is linked to the same row (bit 16).
    pub fn copies_links(&self) -> bool {
        self.options & OPTION_NO_COPIED_LINKS == 0
    }
}
