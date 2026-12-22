//! Which page a name or a number finds in a list of pages, by position.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Page;
use diacraft_formula::Index;

/// Which page a name or a number finds in a list of pages, by position.
pub(super) struct Finder {
    /// By `NameU` or `Name`: the first page that has it as either.
    named: HashMap<Arc<str>, usize>,
    /// By `NameU` alone.
    universal: HashMap<Arc<str>, usize>,
}

impl Finder {
    pub(super) fn of<'p>(pages: impl Iterator<Item = &'p Arc<Page>>) -> Finder {
        let mut named: HashMap<Arc<str>, usize> = HashMap::new();
        let mut universal: HashMap<Arc<str>, usize> = HashMap::new();
        for (at, page) in pages.enumerate() {
            if let Some(u) = &page.name_u {
                named.entry(Arc::clone(u)).or_insert(at);
                universal.entry(Arc::clone(u)).or_insert(at);
            }
            named.entry(Arc::clone(&page.name)).or_insert(at);
        }
        Finder { named, universal }
    }

    /// The position of the page `index` finds.
    pub(super) fn find(&self, index: &Index) -> Option<usize> {
        match index {
            Index::Name(name) => self.named.get(&**name).copied(),
            Index::Number(n) => self.universal.get(n.to_string().as_str()).copied(),
        }
    }
}
