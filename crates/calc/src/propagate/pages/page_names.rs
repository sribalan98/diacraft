//! The page names an edit gave another reading: the names that found one page and find another or none (or found none and find one), and the names of the pages that were renamed, added or taken away.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Page};

use super::{Designator, ListReads};

/// The page names an edit gave another reading: the names that found one page and find another or none (or found none and find one), and the names of the pages that were renamed, added or
/// taken away. With whether the list of pages changed (its order, its count, which are background pages), which `PAGENAME()`, `PAGENUMBER()` and the like read. **A command that changes the
/// pages makes it from the document before and the one after** ([`PageNames::between`]) and puts it in [`Changes::page_names`](crate::propagate::changes::Changes::page_names), and [`commit_changed_across`](crate::propagate::pages::commit_changed_across) works out the cells that name them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageNames {
    pub(super) names: Vec<Designator>,
    pub(crate) list: ListReads,
}

impl PageNames {
    /// Whether nothing was given another reading.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty() && !self.list.any()
    }

    /// What `after` gave another reading than `before`: nothing for two drawings whose lists of pages are the same pages in the same places, which costs a comparison by pointer of each
    /// page. At most [`diacraft_doc::MAX_PAGES`] pages are looked at in each, three names each.
    pub fn between(before: &Document, after: &Document) -> PageNames {
        let same = before.pages.is_same_list_as(&after.pages)
            || (before.pages.len() == after.pages.len()
                && before.pages.iter().zip(after.pages.iter()).all(|(a, b)| Arc::ptr_eq(a, b) || same_in_the_list(a, b)));
        if same {
            return PageNames::default();
        }
        let (was, now) = (found_by_name(before), found_by_name(after));
        let mut names: Vec<Designator> = Vec::new();
        names.extend(now.iter().filter(|(d, id)| was.get(*d) != Some(*id)).map(|(d, _)| d.clone()));
        names.extend(was.keys().filter(|d| !now.contains_key(*d)).cloned());
        // A page renamed keeps the names a formula reads it by, and its new name is read by `PAGENAME()`: the names it had and has are both given.
        let first_by_id = |doc: &Document| -> HashMap<u32, Arc<Page>> {
            let mut by_id: HashMap<u32, Arc<Page>> = HashMap::with_capacity(doc.pages.len());
            for page in doc.pages.iter() {
                by_id.entry(page.id).or_insert_with(|| Arc::clone(page));
            }
            by_id
        };
        let (before_by_id, after_by_id) = (first_by_id(before), first_by_id(after));
        for page in after.pages.iter() {
            match before_by_id.get(&page.id) {
                Some(old) if old.name == page.name && old.name_u == page.name_u => {}
                Some(old) => {
                    names.extend(Designator::naming(old));
                    names.extend(Designator::naming(page));
                }
                None => names.extend(Designator::naming(page)),
            }
        }
        for page in before.pages.iter().filter(|p| !after_by_id.contains_key(&p.id)) {
            names.extend(Designator::naming(page));
        }
        names.sort();
        names.dedup();
        // The order is another when the pages are not the same pages in the same places, background or not and showing the same background: a rename alone leaves it as it was.
        let reordered = before.pages.len() != after.pages.len()
            || before.pages.iter().zip(after.pages.iter()).any(|(a, b)| a.id != b.id || a.background != b.background || a.back_page != b.back_page);
        PageNames { names, list: ListReads { names: true, order: reordered } }
    }
}

/// Whether two pages are the same as far as a reader of the list of pages goes: the `ID`, the names, the type and the page they are shown over.
fn same_in_the_list(a: &Page, b: &Page) -> bool {
    a.id == b.id && a.name == b.name && a.name_u == b.name_u && a.background == b.background && a.back_page == b.back_page
}

/// The page each designator finds in `doc`, as the evaluator finds it (`names.rs`): a `NameU` of any page of the list comes before a `Name`, and of two of one kind the first page of the list.
fn found_by_name(doc: &Document) -> HashMap<Designator, u32> {
    let mut table: HashMap<Designator, u32> = HashMap::with_capacity(doc.pages.len().saturating_mul(3));
    for page in doc.pages.iter() {
        for one in Designator::by_universal_name(page) {
            table.entry(one).or_insert(page.id);
        }
    }
    for page in doc.pages.iter() {
        table.entry(Designator::by_local_name(page)).or_insert(page.id);
    }
    table
}
