//! What the file tests ask that needs nothing private to a file's own state: the page part in view, the notes of an open, the
//! message of a failed open and the save note.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The part of the page in view that the drawing area shows (lower left, then upper right, paper inches), for what places something there; `None` before it has been drawn.
    pub fn visible_page_part(&mut self) -> Option<((f64, f64), (f64, f64))> {
        let page = self.current_page()?;
        let cx = self.cx_of(page)?;
        let ((x0, y0), (x1, y1)) = cx.view.visible(cx.area);
        Some(((x0.max(0.0), y0.max(0.0)), (x1.min(cx.settings.size.0), y1.min(cx.settings.size.1))))
    }

    /// The notes the open of the drawing gave, as the status bar's list says them (for a test).
    pub fn open_notes(&self) -> Vec<String> {
        self.opening.reading.iter().map(|finding| finding.text.clone()).collect()
    }

    /// Dismisses the message about a file that could not be opened.
    pub fn dismiss_open_error(&mut self) {
        self.opening.banner = None;
    }

    /// Takes the save note away (the person dismissed it).
    pub fn dismiss_save_note(&mut self) {
        self.saving.note = None;
    }
}
