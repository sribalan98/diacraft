//! A read on its way.

use diacraft_ui_egui::system_clipboard::{PendingOffer, ShapesOffer};

use super::Slot;

/// A read on its way.
pub(super) struct Reading(pub(super) Slot<ShapesOffer>);

impl PendingOffer for Reading {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.try_borrow_mut().ok().and_then(|mut slot| slot.take())
    }
}
