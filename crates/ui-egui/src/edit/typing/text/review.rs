//! A shape's text open for reading only, with one word selected: what the Spelling window shows while it stops at the word.
//!
//! The reading view is the text editor with its keyboard and its pointer off. It takes no key, sends nothing when it closes, and its words are marked as an open
//! editor's are.

use diacraft_engine::draw::shown_text_view;
use serde_json::json;

use super::storable;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Opens the text of shape `id` of `page` for reading, with its characters `start..end` selected, its page on view and the shape selected. An editor that is
    /// open ends first.
    pub(crate) fn open_review(&mut self, page: u32, id: u32, start: usize, end: usize) {
        self.close_review();
        if self.page_on_view() != Some(page)
            && let Err(e) = self.execute("page.select", &json!({"id": page}))
        {
            self.set_notice(&e.to_string());
            return;
        }
        self.select(&[id]);
        let held = self.session.document().and_then(|doc| shown_text_view(doc, page, id)).is_some();
        if !held {
            return;
        }
        self.open_text_box(page, id, Some((start, end)));
        if let Some(editing) = self.ui.edit.text.as_mut() {
            editing.review = true;
        }
    }

    /// Sends what is typed and opens the Spelling window at the word that starts at character `start` of the editor's text.
    pub(crate) fn open_spelling_at_word(&mut self, start: usize) {
        let Some(editing) = self.ui.edit.text.as_ref() else { return };
        // Counted in the characters the shape holds once the text is sent.
        let at = storable(&editing.text.chars().take(start).collect::<String>()).chars().count();
        let (page, edited) = (editing.page, editing.new.is_none().then_some(editing.id));
        self.commit_pending_text();
        // A new box has no shape until its text is sent: it is then the one selected.
        let shape = edited.or_else(|| self.ui.edit.selection().first().copied());
        let from = shape.map(|id| json!({"page": page, "id": id, "at": at}));
        if let Err(e) = self.open_spelling(from) {
            self.set_notice(&e);
        }
    }

    /// Ignore, for the word that fills the characters `range` of the open editor's text: the check passes over that place for as long as the drawing is open. The place is read
    /// in the drawing as it will be once the editor's text is sent, so that it is the place the check finds then. Nothing is sent, and the editor stays open.
    pub(crate) fn pass_over_editor_word(&mut self, range: &std::ops::Range<usize>, word: &str) -> Result<bool, String> {
        let Some(editing) = self.ui.edit.text.as_ref().filter(|editing| editing.new.is_none()) else {
            return Err("the text is not of a shape yet".to_owned());
        };
        // Counted in the characters the shape holds once the text is sent.
        let count = |n: usize| storable(&editing.text.chars().take(n).collect::<String>()).chars().count();
        let (start, end, page) = (count(range.start), count(range.end), editing.page);
        let Some((doc, shape)) = self.ui.edit.text_canvas.placed().map(|placed| (std::sync::Arc::clone(&placed.doc), placed.shape)) else {
            return Err("the text has not been drawn yet".to_owned());
        };
        self.session.pass_over_in_editor_text(&doc, page, shape, start, end, word)
    }

    /// Whether a reading view is open.
    pub(in crate::edit) fn reviewing(&self) -> bool {
        self.ui.edit.text.as_ref().is_some_and(|editing| editing.review)
    }

    /// Closes the reading view, if one is open. It sends nothing.
    pub(crate) fn close_review(&mut self) {
        if self.ui.edit.text.as_ref().is_some_and(|editing| editing.review) {
            self.ui.edit.text = None;
            self.ui.edit.text_canvas.forget_open();
        }
    }
}
