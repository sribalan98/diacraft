//! The parts of the document part that differ from the baseline.

/// What changed in the document part since the baseline.
pub(super) struct DocumentChanges {
    pub(super) styles: bool,
    pub(super) colors: bool,
    pub(super) fonts: bool,
    pub(super) sheet: bool,
    pub(super) unknown: bool,
    pub(super) words: bool,
}

impl DocumentChanges {
    /// Whether any part of the document part changed.
    pub(super) fn any(&self) -> bool {
        self.styles || self.colors || self.fonts || self.sheet || self.words || self.unknown
    }

    /// Whether only the Snap and Glue words changed.
    pub(super) fn only_words(&self) -> bool {
        self.words && !(self.styles || self.colors || self.fonts || self.sheet)
    }
}
