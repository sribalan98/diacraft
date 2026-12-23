//! Where a leg's handle is drawn, as the tests read it, behind the `test-support` feature.

use egui::Pos2;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The screen point of the handle on leg `leg` of connector `id` as the last frame drew it: where a client takes hold. `None` for a connector with no handles, a leg that has
    /// none and a connector that is not the one selected.
    pub fn connector_leg_point(&self, id: u32, leg: usize) -> Option<Pos2> {
        let cx = self.cx_of(self.ui.page?)?;
        let legs = self.ui.edit.legs.as_ref().filter(|l| l.connector() == id)?;
        let handle = legs.handles(cx.view.scale()).into_iter().find(|h| h.leg == leg)?;
        Some(cx.screen_at(handle.at))
    }
}
