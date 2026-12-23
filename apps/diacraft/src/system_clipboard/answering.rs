//! Paste Special's answer from the service's thread.

use diacraft_clipboard::{ClipboardError, Pending};
use diacraft_ui_egui::system_clipboard::PendingAnswer;

/// Paste Special's answer from the service's thread.
pub(super) struct Answering<T>(pub(super) Pending<T>, pub(super) fn(ClipboardError) -> T);

impl<T> PendingAnswer<T> for Answering<T> {
    fn poll(&mut self) -> Option<T> {
        self.0.poll().map(|answer| answer.unwrap_or_else(self.1))
    }
}
