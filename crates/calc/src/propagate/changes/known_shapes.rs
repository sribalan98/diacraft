//! What `changes_between_with` remembers from one call to the next: a page whose shapes were indexed by `ID` (`index_shapes`) within the size the index allows (two of one list alike are told apart by their order), so that a copy of it that holds the same `ID`s in the same places is one too, without the pass.

use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, Page, ShapeList};

use super::index_shapes;

/// What `changes_between_with` remembers from one call to the next: a page whose shapes were indexed by `ID` (`index_shapes`) within the size the index allows (two of one list
/// alike are told apart by their order), so that a copy of it that holds the same `ID`s in the same places is one too, without the pass.
#[derive(Debug, Default)]
pub(crate) struct KnownShapes {
    pub(super) indexed: Option<Arc<Page>>,
}

impl KnownShapes {
    /// Whether `page`'s shapes are as `index_shapes` wants them (an index is made of them: the tree is within its size): by the page it remembers where the two hold the
    /// same `ID`s in the same places, and otherwise by the pass. Remembers `page` when it is.
    pub(super) fn covers(&mut self, page: &Arc<Page>) -> bool {
        if let Some(known) = &self.indexed
            && (Arc::ptr_eq(known, page) || same_ids(&known.shapes, &page.shapes, 0))
        {
            self.indexed = Some(Arc::clone(page));
            return true;
        }
        self.indexed = index_shapes(&page.shapes).map(|_| Arc::clone(page));
        self.indexed.is_some()
    }
}

/// Whether two lists of shapes hold the same `ID`s in the same places, as far as `index_shapes` looks (down to [`MAX_SHAPE_DEPTH`]). Lists, chunks and shapes that are the same
/// allocation are the same and are skipped.
fn same_ids(old: &ShapeList, new: &ShapeList, depth: usize) -> bool {
    if old.is_same_list_as(new) {
        return true;
    }
    if old.len() != new.len() {
        return false;
    }
    for (a_chunk, b_chunk) in old.chunk_arcs().iter().zip(new.chunk_arcs()) {
        if a_chunk.len() != b_chunk.len() {
            return false;
        }
        if Arc::ptr_eq(a_chunk, b_chunk) {
            continue;
        }
        for (a, b) in a_chunk.iter().zip(b_chunk.iter()) {
            if Arc::ptr_eq(a, b) {
                continue;
            }
            if a.id != b.id || (depth + 1 < MAX_SHAPE_DEPTH && !same_ids(&a.children, &b.children, depth + 1)) {
                return false;
            }
        }
    }
    true
}
