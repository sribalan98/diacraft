//! How a group of a page finds its entry in [`PageGroups`]: by its number among the groups of its name (an entry the writer made for a group with no key of its own, which has `nth` always), by its name alone (an entry with no `nth`, which binds only while the name is unique on the page), or not at all.

use crate::ext::docfile::GroupEntry;
use crate::ext::docfile::PageGroups;

/// How a group of a page finds its entry in [`PageGroups`]: by its number among the groups of its name (an entry the writer made for a group with no key of its own, which
/// has `nth` always), by its name alone (an entry with no `nth`, which binds only while the name is unique on the page), or not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Binding {
    No,
    Nth(u32),
    Name,
}

impl Binding {
    /// How the group called `name`, the `nth` of its name on the page, finds an entry in `groups`; `unique` is whether no other group of the page has the name. An entry
    /// with an `nth` is found first, then an entry with none, and that one only for a group that holds its name alone.
    pub(crate) fn of(groups: &PageGroups, name: &str, nth: u32, unique: bool) -> Binding {
        if groups.is_empty() {
            return Binding::No;
        }
        if groups.contains_key(&(name.to_owned(), Some(nth))) {
            Binding::Nth(nth)
        } else if unique && groups.contains_key(&(name.to_owned(), None)) {
            Binding::Name
        } else {
            Binding::No
        }
    }

    /// The key of the entry in `groups` for the group called `name`.
    fn key(self, name: &str) -> Option<(String, Option<u32>)> {
        match self {
            Binding::No => None,
            Binding::Nth(n) => Some((name.to_owned(), Some(n))),
            Binding::Name => Some((name.to_owned(), None)),
        }
    }

    /// The entry the group called `name` is bound to, still in `groups`.
    pub(crate) fn get<'g>(self, groups: &'g PageGroups, name: &str) -> Option<&'g GroupEntry> {
        self.key(name).and_then(|key| groups.get(&key))
    }

    /// The entry the group called `name` is bound to, taken out of `groups` (an entry is for one group).
    pub(crate) fn take(self, groups: &mut PageGroups, name: &str) -> Option<GroupEntry> {
        self.key(name).and_then(|key| groups.remove(&key))
    }
}
