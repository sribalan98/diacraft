//! An answer known at once.

use diacraft_ui_egui::system_clipboard::PendingAnswer;

/// An answer known at once.
pub(super) struct Known<T>(pub(super) Option<T>);

impl<T> PendingAnswer<T> for Known<T> {
    fn poll(&mut self) -> Option<T> {
        self.0.take()
    }
}
