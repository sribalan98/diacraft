use super::{ClipboardPicture, Scope};

impl ClipboardPicture {
    /// Whether the pictures are of a whole page, on its paper.
    pub fn is_whole_page(&self) -> bool {
        matches!(self.0.taken.scope, Scope::Page)
    }
}
