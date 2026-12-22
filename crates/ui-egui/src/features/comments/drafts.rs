//! What the pane keeps of the drawing's comments and shapes, let go when another drawing replaces it.

use super::CommentsUi;

impl CommentsUi {
    /// The comment being written, the card that is open and the boxes of a reply or an edit name comments and shapes of the drawing that is gone.
    pub(crate) fn forget_about_drawing(&mut self) {
        self.composing = None;
        self.open = None;
        self.reply = None;
        self.edit = None;
        self.expanded = None;
        self.scroll_to = None;
    }
}
