//! An offer known at once.

use diacraft_ui_egui::system_clipboard::{PendingOffer, ShapesOffer};

/// An offer known at once.
pub(super) struct Ready(pub(super) Option<ShapesOffer>);

impl PendingOffer for Ready {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.take()
    }
}
