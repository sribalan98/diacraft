//! Where the open text box stood and what its last frame laid out, as the tests read it, behind the `test-support` feature.

use egui::Rect;
use egui::text::CCursor;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The text block of the open editor on the screen in the last frame, which the text is laid out and aligned in.
    pub fn edited_text_area(&self) -> Option<Rect> {
        let shown = self.ui.edit.text.as_ref()?.shown.as_ref()?;
        crate::test_support::edit::text_block_of(&shown.galley)
    }

    /// The rows of the text in the open box as the last frame laid them out: each row's rectangle on the screen and the characters of its text, in the order the rows
    /// stand (top to bottom). Empty when no box is open or none has been drawn.
    pub fn edited_text_rows(&self) -> Vec<(Rect, String)> {
        let Some(shown) = self.ui.edit.text.as_ref().and_then(|t| t.shown.as_ref()) else { return Vec::new() };
        shown.galley.rows.iter().map(|row| (row.rect().translate(shown.at.to_vec2()), row.text().to_owned())).collect()
    }

    /// Where a caret in front of character `index` of the text in the open box is on the screen, as the last frame laid the text out. `None` when no box is open or none
    /// has been drawn.
    pub fn edited_text_caret_rect(&self, index: usize) -> Option<Rect> {
        let shown = self.ui.edit.text.as_ref()?.shown.as_ref()?;
        Some(shown.galley.pos_from_cursor(CCursor::new(index)).translate(shown.at.to_vec2()))
    }

    /// The results of the fields the open text box shows and does not edit, in order.
    pub fn edited_text_fields(&self) -> Vec<String> {
        self.ui.edit.text.iter().flat_map(|t| t.fields.iter().map(|f| f.text.clone())).collect()
    }
}
