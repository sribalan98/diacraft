//! Why the open layers dialog's OK was refused, as the tests read it, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The text OK was refused with, while a layers dialog is open: the New Layer dialog's when it is on view.
    pub fn layers_dialog_error(&self) -> Option<&str> {
        if let Some(new) = self.new_layer() {
            return new.error.as_deref();
        }
        self.ui
            .layers
            .properties
            .as_ref()
            .and_then(|d| d.error.as_deref())
            .or_else(|| self.ui.layers.assign.as_ref().and_then(|d| d.error.as_deref()))
    }
}
