//! The classifiers of a page that is read, with the items each holds, and the list that lays each item out (the first in page order).

use super::super::Problem;
use super::super::page::Page;
use super::super::page::Unique;
use super::super::settings::Settings;
use super::is_classifier;
use super::list_items;
use std::collections::HashMap;

/// The classifiers of a page that is read, with the items each holds, and the list that lays each item out (the first in page order).
pub(in crate::draw::container) struct Classifiers {
    /// In page order: `ID`, items.
    pub(super) lists: Vec<(u32, Vec<u32>)>,
    holder: HashMap<u32, u32>,
}

impl Classifiers {
    pub(in crate::draw::container) fn read(page: &Page<'_>) -> Result<Classifiers, Problem> {
        let mut found = Classifiers { lists: Vec::new(), holder: HashMap::new() };
        for list in &page.containers {
            if page.typed(*list) != Some("List") || !is_classifier(page, *list)? {
                continue;
            }
            // Tied both ways, as the layout takes them.
            let items = list_items(page.doc, page.id, *list)?;
            for item in &items {
                found.holder.entry(*item).or_insert(*list);
            }
            found.lists.push((*list, items));
        }
        Ok(found)
    }

    pub(in crate::draw::container) fn is_empty(&self) -> bool {
        self.lists.is_empty()
    }

    /// The classifier that lays `item` out.
    pub(in crate::draw::container) fn holder_of(&self, item: u32) -> Option<u32> {
        self.holder.get(&item).copied()
    }

    pub(in crate::draw::container) fn contains(&self, list: u32) -> bool {
        self.lists.iter().any(|(l, _)| *l == list)
    }

    /// The items of the classifier `list`, as the page was read.
    pub(in crate::draw::container) fn items_of(&self, list: u32) -> Option<&[u32]> {
        self.lists.iter().find(|(l, _)| *l == list).map(|(_, items)| items.as_slice())
    }

    /// Whether the classifier takes and loses no item: Lock Container, or a locked layer.
    pub(super) fn frozen(page: &Page<'_>, list: u32) -> Result<(bool, bool), Problem> {
        Ok((Settings::read(page, list)?.locked, page.on_locked_layer(list)?))
    }
}

/// The items of the classifiers among `lists` given, and the containers those lists are in, for the steps that run after a change that took items out.
pub(in crate::draw::container) fn lists_of_items(page: &Page<'_>, classifiers: &Classifiers, ids: &[u32]) -> Vec<u32> {
    let mut out = Unique::new();
    for id in ids {
        if page.has(*id)
            && let Some(list) = classifiers.holder_of(*id)
        {
            out.push(list);
        }
    }
    out.into_vec()
}
