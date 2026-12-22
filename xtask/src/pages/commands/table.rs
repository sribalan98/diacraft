//! The generated block of one page.

use std::collections::BTreeSet;

/// The name of the index's block.
pub(super) const INDEX: &str = "index";

/// What one page of `docs/commands/` holds between its markers.
#[derive(Debug)]
pub(super) struct Table {
    /// The name in the markers: the page's name, or [`INDEX`] for `README.md`.
    pub(super) group: String,
    /// The lines between the markers, each with its line end.
    pub(super) text: String,
    /// The command ids the block holds, which a hand-written `Results` table names. Empty for the index.
    pub(super) ids: BTreeSet<String>,
}

impl Table {
    /// The page's path from the root.
    pub(super) fn path(&self) -> String {
        if self.group == INDEX { "docs/commands/README.md".to_owned() } else { format!("docs/commands/{}.md", self.group) }
    }

    /// The title a page that is created is given.
    pub(super) fn title(&self) -> String {
        if self.group == INDEX {
            return "Commands".to_owned();
        }
        let mut chars = self.group.chars();
        let first = chars.next().map(|c| c.to_ascii_uppercase()).unwrap_or_default();
        format!("{first}{} commands", chars.as_str())
    }
}
