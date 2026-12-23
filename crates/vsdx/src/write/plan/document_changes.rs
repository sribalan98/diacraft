//! The parts of the document part that differ from the baseline.

use std::collections::HashSet;

use diacraft_doc::Document;

/// What changed in the document part since the baseline.
pub(super) struct DocumentChanges {
    pub(super) styles: bool,
    pub(super) colors: bool,
    pub(super) fonts: bool,
    pub(super) sheet: bool,
    pub(super) unknown: bool,
    pub(super) words: bool,
    /// The pages of the baseline that the model holds no more, by `ID`: the part may name them.
    pub(super) gone_pages: HashSet<u32>,
    /// Whether the row of one of them was taken out of the part: set by the patch.
    pub(super) unpublished: bool,
}

impl DocumentChanges {
    /// What `doc` changed of `base`. The unknown elements of the document, other than its Snap & Glue words, are written as the model has them (a change to them is the model's:
    /// a drawing another program changed); the words alone are patched where they sit.
    pub(super) fn of(base: &Document, doc: &Document, new_file: bool) -> DocumentChanges {
        let unknown = !new_file && !base.same_but_snap_words(doc);
        let pages: HashSet<u32> = doc.pages.iter().map(|p| p.id).collect();
        DocumentChanges {
            styles: base.styles != doc.styles,
            colors: base.colors != doc.colors,
            fonts: base.fonts != doc.fonts,
            sheet: base.sheet != doc.sheet,
            unknown,
            words: !unknown && base.snap_words() != doc.snap_words(),
            gone_pages: base.pages.iter().map(|p| p.id).filter(|id| !pages.contains(id)).collect(),
            unpublished: false,
        }
    }

    /// Whether any part of the document part may differ.
    pub(super) fn any(&self) -> bool {
        self.styles || self.colors || self.fonts || self.sheet || self.words || self.unknown || !self.gone_pages.is_empty()
    }

    /// Whether only the Snap and Glue words of the part change.
    pub(super) fn only_words(&self) -> bool {
        self.words && !(self.styles || self.colors || self.fonts || self.sheet || self.unpublished)
    }

    /// Whether only pages went, so that the part differs only if it names one.
    pub(super) fn only_gone_pages(&self) -> bool {
        !(self.styles || self.colors || self.fonts || self.sheet || self.words || self.unknown)
    }
}
