//! What is typed about a comment in the Comments pane: the box whose text would be lost, the way back to it, and what another drawing forgets.
//!
//! A new comment, a reply or a change that holds text stays open. A press that would open another box brings that one into view with the
//! keyboard instead, and nothing is asked.

use egui::Ui;

use super::{CommentsUi, Filter};
use crate::app::DiacraftApp;

/// A box of the pane that text is typed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Boxed {
    /// The new comment's.
    New,
    /// The reply to the comment with this id.
    Reply(u32),
    /// The changed text of the comment or reply with this id.
    Edit(u32),
}

impl DiacraftApp {
    /// Forgets what is typed and open about the drawing that was replaced. The Filter by entry is the window's and stays.
    pub(crate) fn forget_comments(&mut self) {
        let filter = std::mem::take(&mut self.ui.comments.filter);
        self.ui.comments = CommentsUi { filter, ..CommentsUi::default() };
    }

    /// Brings the box that holds typed text into view with the keyboard; false when no box holds any, and then another box may open.
    pub(super) fn go_to_typed_box(&mut self) -> bool {
        let Some(boxed) = self.typed_box() else { return false };
        if let Boxed::Reply(id) | Boxed::Edit(id) = boxed {
            self.list_comment(id);
        }
        self.ui.comments.focus_next = Some(boxed);
        true
    }

    /// The box whose text another box would drop: a new comment or a reply that is not blank, or a comment's text that is not the one it has. A box
    /// of a comment that is gone holds none.
    fn typed_box(&mut self) -> Option<Boxed> {
        self.comments_listing();
        let comments = &self.ui.comments;
        if comments.composing.as_ref().is_some_and(|c| !c.text.trim().is_empty()) {
            return Some(Boxed::New);
        }
        if let Some((to, text)) = &comments.reply
            && !text.trim().is_empty()
            && self.comment_text_of(*to).is_some()
        {
            return Some(Boxed::Reply(*to));
        }
        let (id, text) = comments.edit.as_ref()?;
        self.comment_text_of(*id).is_some_and(|was| was != text).then_some(Boxed::Edit(*id))
    }

    /// Whether another comment than `id` has its text changed and not saved: its box must stay, so the box of `id` is not offered to type in.
    pub(super) fn another_text_typed(&self, id: u32) -> bool {
        self.ui.comments.edit.as_ref().is_some_and(|(other, text)| *other != id && self.comment_text_of(*other).is_some_and(|was| was != text))
    }

    /// The text the comment or reply `id` has, as the listing read it.
    fn comment_text_of(&self, id: u32) -> Option<&str> {
        self.ui.comments.listing.as_ref()?.rows.iter().find(|r| r.id == id).map(|r| r.text.as_str())
    }

    /// The Filter by entry goes back to All when it hides the card or the entry of the comment `id`.
    fn list_comment(&mut self, id: u32) {
        let on_view = self.current_page();
        let Some(listing) = self.ui.comments.listing.as_ref() else { return };
        let Some(row) = listing.rows.iter().find(|r| r.id == id) else { return };
        let root = row.parent.unwrap_or(row.id);
        let Some(root) = listing.rows.iter().find(|r| r.id == root) else { return };
        let filter = &self.ui.comments.filter;
        if !(filter.lists(root, listing.rows.iter().filter(|r| r.parent == Some(root.id)), on_view) && filter.shows(row)) {
            self.ui.comments.filter = Filter::All;
        }
    }

    /// Gives the box the keyboard and brings it into view when that was asked. Not in the pass of a click, which takes the focus back.
    pub(super) fn take_keys_wish(&mut self, ui: &Ui, edit: &egui::Response, boxed: Boxed) {
        if self.ui.comments.focus_next != Some(boxed) {
            return;
        }
        if ui.input(|i| i.pointer.any_released()) {
            ui.ctx().request_repaint();
            return;
        }
        self.ui.comments.focus_next = None;
        edit.request_focus();
        edit.scroll_to_me(None);
    }
}
