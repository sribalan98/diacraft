//! What the `page` entries keyed by `master` say of the master pages of the file (item 4): which is a background page and which is a copy of one made for another page size.

/// What the `page` entries keyed by `master` say of the master pages of the file (item 4): which is a background page and which is a copy of one made for
/// another page size.
#[derive(Debug, Default)]
pub(crate) struct MasterMarks {
    pub(super) copy_of: std::collections::HashMap<String, String>,
    pub(super) backgrounds: std::collections::HashSet<String>,
}

impl MasterMarks {
    /// The master page `name` is a copy of.
    pub(crate) fn copy_of(&self, name: &str) -> Option<&str> {
        self.copy_of.get(name).map(String::as_str)
    }

    /// Whether the entry of the master page `name` says it is a background page.
    pub(crate) fn is_background(&self, name: &str) -> bool {
        self.backgrounds.contains(name)
    }

    /// Whether the file has an entry for the master page `name`.
    pub(crate) fn marks(&self, name: &str) -> bool {
        self.is_background(name) || self.copy_of(name).is_some()
    }
}
