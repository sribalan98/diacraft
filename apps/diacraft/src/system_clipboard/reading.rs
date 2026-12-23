//! A read of the desktop clipboard that is under way, as the window polls it for shapes.

use diacraft_clipboard::Pending;
use diacraft_ui_egui::system_clipboard::{PendingOffer, ShapesOffer};

use super::offer_of;

pub(super) struct Reading(pub(super) Pending<ShapesOffer>);

impl PendingOffer for Reading {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.poll().map(|answer| answer.unwrap_or_else(offer_of))
    }
}
