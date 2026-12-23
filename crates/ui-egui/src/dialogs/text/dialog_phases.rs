//! The phases before the Text dialog is drawn: its height, the key state, font discovery and the face the shapes are drawn in.

use egui::{Context, Rect};

use super::TextDialog;
use crate::app::DiacraftApp;
use crate::features::format::Mix;

impl DiacraftApp {
    /// The machine's faces are found on a thread of their own the first time they are wanted (`font_list.rs`).
    pub(super) fn start_text_dialog_fonts(&mut self, ctx: &Context) {
        self.ui.format.fonts.start(ctx);
    }

    /// The face the shapes are drawn in is read again when the machine's faces come in while the dialog is open (the view's key holds whether they are in
    /// hand), unless the person has chosen a face: the box names what is drawn, not what it named when the dialog opened.
    pub(super) fn refresh_text_dialog_font(&self, dialog: &mut TextDialog) {
        if dialog.draft.font.is_none()
            && let Mix::One(font) = self.font_mix()
        {
            dialog.start.font = font;
        }
    }
}

/// The height of the scrolling content: the Font tab (the face, its list, the size, the styles, Case, Position, the whole palette, Language and Transparency) is about 560 points tall and the
/// card's frame about 130 more: it shows whole in a window of about 700 points or more. In a shorter window the tab scrolls, and the scroll bar is drawn (not
/// the one that shows only when the pointer is over it), so that nothing is hidden without a sign.
pub(super) fn text_dialog_content_height(screen: Rect) -> f32 {
    (screen.height() - 170.0).clamp(150.0, 520.0)
}

/// A list open in the dialog takes Escape for itself: read before the dialog is drawn, as egui closes the list in this frame.
pub(super) fn text_dialog_list_open(ctx: &Context) -> bool {
    egui::Popup::is_any_open(ctx)
}
