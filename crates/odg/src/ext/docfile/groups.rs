//! The `group` entries of the file, by the page they are for and then by the group: a page is found by its `draw:name` and its
//! number among the pages of that name, a group by its `draw:name` (empty for none) and, **when the entry has an `nth`**, its number among the groups
//! of that name on the page, counted in the pre-order of the page, members of groups included.

use crate::ext::docfile::PageGroups;

/// The `group` entries of the file, by the page they are for and then by the group: a page is found by
/// its `draw:name` and its number among the pages of that name, a group by its `draw:name` (empty for none) and, **when the entry has an `nth`**, its number among the
/// groups of that name on the page, counted in the pre-order of the page, members of groups included. **An entry with no `nth` is keyed by the name alone, which the
/// writer saw unique on the page: it binds to a group only while exactly one group of the page has that name** ([`Binding`]; the reader's side).
/// **The first entry for a key stands**; the rest are read, charged, and left out.
#[derive(Default)]
pub(crate) struct Groups {
    pub(super) pages: std::collections::HashMap<(String, u32), PageGroups>,
    /// How many pages of each name have been read, so that the next one is told apart from them.
    seen: std::collections::HashMap<String, u32>,
    /// How many entries of the pages read no group of the page took (a group renamed or taken away by another program).
    left_over: usize,
}

impl Groups {
    /// Takes the entries for the next page called `name`: it is the first of that name, or the one after those taken before it.
    pub(crate) fn take_page(&mut self, name: &str) -> PageGroups {
        let count = self.seen.entry(name.to_owned()).or_insert(0);
        *count = count.saturating_add(1);
        self.pages.remove(&(name.to_owned(), *count)).unwrap_or_default()
    }

    /// Notes that `n` entries of a page just read were taken by no group of it.
    pub(crate) fn leave(&mut self, n: usize) {
        self.left_over = self.left_over.saturating_add(n);
    }

    /// How many entries of the pages read no group took.
    pub(crate) fn left_over(&self) -> usize {
        self.left_over
    }

    /// How many entries are for pages the drawing does not have (those not taken).
    pub(crate) fn unclaimed(&self) -> usize {
        self.pages.values().flat_map(std::collections::HashMap::values).filter(|e| !e.is_item_only()).count()
    }
}
