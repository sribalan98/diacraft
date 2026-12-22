//! Where the yellow handle of the callout selected is drawn, as the tests read it, behind the `test-support` feature.

use egui::Pos2;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The screen point of the yellow handle of callout `id` as the last frame drew it: where a client takes hold. `None` for a shape that is not the callout selected.
    pub fn callout_tip_point(&self, id: u32) -> Option<Pos2> {
        let cx = self.cx_of(self.ui.page?)?;
        let tip = self.ui.edit.tip.filter(|t| t.id == id)?;
        Some(cx.screen_at(tip.at))
    }
}
