//! What a tile of a gallery does when it is chosen.

use egui::Ui;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::ribbon::controls::chosen;
use crate::ribbon::spec::Ctl;

/// What a tile of a gallery does when it is chosen.
pub(super) struct Choice<'a> {
    pub(super) ctl: &'a Ctl,
    pub(super) adds: bool,
}

impl Choice<'_> {
    /// The params of the control's command for the look `id`.
    fn params(&self, id: &str) -> Value {
        if self.adds { json!({"style": id}) } else { json!({"op": "style", "value": id}) }
    }

    /// The page shows the look `id` while the pointer rests on its tile (`gallery_preview.rs`).
    pub(super) fn offer(&self, app: &mut DiacraftApp, ui: &Ui, resp: &egui::Response, enabled: bool, id: &str) {
        if let Some(command) = self.ctl.command {
            app.offer_preview(ui.ctx(), resp, enabled, command, || self.params(id));
        }
    }

    /// Sends the control's command with the look `id`, and closes the menu.
    pub(super) fn press(&self, app: &mut DiacraftApp, ui: &Ui, id: &str) {
        if let Some(command) = self.ctl.command {
            app.run_ribbon_params(ui.ctx(), command, &self.params(id));
        }
        chosen(app, ui);
    }
}
