//! What the model changed.

use crate::write::{PageDiff, elements, splice};

/// What the model changed.
#[derive(Debug, Default)]
pub(crate) struct Diff {
    /// One entry for each page of the model, in its order.
    pub pages: Vec<PageDiff>,
    /// The packaged drawing's document properties have changed.
    pub metadata: bool,
    /// What the model did to the pages: which it added, took away, moved and renamed.
    pub structure: super::super::structure::Structure,
    /// What the save does to DiaCraft's document file, when the model holds other document-level data than the file does.
    pub docfile: Option<crate::ext::docfile::Change>,
    /// The style sheets the model has that the file lacks, written as common styles of `styles.xml`, and the names shapes' parents are written with (`newstyles.rs`).
    pub styles: splice::styles::newstyles::Plan,
    /// The layers of the model's pages that no page of the file reads, which the save adds to the document's layer set of `styles.xml` (`layers::new_layers`).
    pub new_layers: Vec<elements::layers::NewLayer>,
    /// The layers of the document's layer set whose `Visible`, `Print` or `Lock` the model changed, with their new flags: the save writes their `draw:display` and
    /// `draw:protected` (`layers::reflagged`).
    pub layer_flags: Vec<elements::layers::NewLayer>,
    /// The pages' master pages and layouts as the save leaves them, with what it does to the master pages of background pages (`pages.rs`, `backgrounds.rs`).
    pub pages_plan: splice::styles::pages::PagesPlan,
}

impl Diff {
    pub(crate) fn any(&self) -> bool {
        self.metadata
            || self.pages.iter().any(PageDiff::any)
            || self.docfile.is_some()
            || self.structure.any()
            || !self.styles.is_empty()
            || !self.new_layers.is_empty()
            || !self.layer_flags.is_empty()
            || self.pages_plan.back.any()
    }
}
