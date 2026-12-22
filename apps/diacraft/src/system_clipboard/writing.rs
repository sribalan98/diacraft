//! A write to the desktop clipboard that is under way, as the window polls it.

use diacraft_clipboard::{Pending, Written};
use diacraft_ui_egui::system_clipboard::PendingPut;

use super::said;

pub(super) struct Writing(pub(super) Pending<Written>);

impl PendingPut for Writing {
    fn poll(&mut self) -> Option<Result<Written, String>> {
        self.0.poll().map(said)
    }

    fn cancel(&mut self) {
        self.0.cancel();
    }
}
