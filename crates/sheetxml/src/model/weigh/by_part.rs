//! What a drawing holds, taken apart by its pages and masters: for a caller that holds one of them at a time.

use std::sync::Arc;

use diacraft_doc::{Document, Page, ShapeList};

use super::{WALKS, Way, Weigh};

/// What a drawing holds, in bytes, each allocation once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldByPart {
    /// All of it.
    pub whole: u64,
    /// All of it but the shapes of its pages and masters.
    pub but_shapes: u64,
    /// The most that the shapes of one page or master hold beside what the ones before it do.
    pub largest: u64,
}

/// What `doc` holds, by its pages and masters ([`HeldByPart`]), counted in one walk as [`super::held_bytes_of`] counts it.
#[must_use]
pub fn held_by_part(doc: &Document) -> HeldByPart {
    WALKS.with(|c| c.set(c.get().saturating_add(1)));
    let mut w = Weigh::new(Way::Held, u64::MAX);
    let mut heads = doc.clone();
    for at in 0..heads.pages.len() {
        if let Some(page) = heads.pages.get_mut(at) {
            Arc::make_mut(page).shapes = ShapeList::new();
        }
    }
    for at in 0..heads.masters.len() {
        if let Some(master) = heads.masters.get_mut(at) {
            Arc::make_mut(master).shapes = ShapeList::new();
        }
    }
    w.document(&heads, None);
    let but_shapes = w.total;
    // (Each is kept to the end of the walk, which knows an allocation by its address.)
    let lists = doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes));
    let parts: Vec<Document> = lists.filter(|shapes| !shapes.is_empty()).map(one_page).collect();
    let mut largest = 0;
    for part in &parts {
        let before = w.total;
        w.document(part, None);
        largest = largest.max(w.total.saturating_sub(before));
    }
    HeldByPart { whole: w.total, but_shapes, largest }
}

/// A document of one page that holds `shapes`.
fn one_page(shapes: &ShapeList) -> Document {
    let mut page = Page::new(0, "");
    page.shapes = shapes.clone();
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    doc
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/weigh/by_part/tests.rs"]
mod tests;
