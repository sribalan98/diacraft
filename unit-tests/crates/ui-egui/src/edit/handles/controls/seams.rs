//! Where the control handle of the shape selected is drawn, as the tests read it, behind the `test-support` feature.

use egui::Pos2;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The screen point of the control handle of row `index` (its place in the section, from 0) of shape `id` as the last frame drew it: where a client takes hold. `None`
    /// for a row with no handle drawn and for a shape that is not the one selected.
    pub fn control_handle_point(&self, id: u32, index: usize) -> Option<Pos2> {
        let cx = self.cx_of(self.ui.page?)?;
        let handle = self.ui.edit.controls.as_ref().filter(|h| h.shape() == id)?.get(index)?;
        Some(cx.screen_at(handle.at))
    }
}
