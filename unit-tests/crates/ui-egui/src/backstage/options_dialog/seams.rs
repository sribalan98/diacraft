//! What the Options dialog shows the tests, behind the `test-support` feature: its boxes, the refusal's words and the editing languages.

use super::OptionsDialog;
use crate::app::DiacraftApp;

impl OptionsDialog {
    /// The words OK was refused with, on whichever page they are said.
    fn refusal(&self) -> Option<&str> {
        #[cfg(not(target_arch = "wasm32"))]
        let recovery = self.recovery.error.as_deref();
        #[cfg(target_arch = "wasm32")]
        let recovery = None;
        self.error.as_deref().or(self.recent_error.as_deref()).or(recovery)
    }
}

impl DiacraftApp {
    /// What the dialog's Developer box shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_shows_developer(&self) -> Option<bool> {
        self.ui.options_dialog.as_ref().map(|d| d.developer)
    }

    /// What the dialog's box "Select shapes partially within area" shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_shows_partial(&self) -> Option<bool> {
        self.ui.options_dialog.as_ref().map(|d| d.partial)
    }

    /// What the dialog's box "Minimum distance between doubled connection points" shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_min_gap_text(&self) -> Option<String> {
        self.ui.options_dialog.as_ref().map(|d| d.min_gap.clone())
    }

    /// What the dialog's box "Show New screen on launch" shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_shows_new_screen(&self) -> Option<bool> {
        self.ui.options_dialog.as_ref().map(|d| d.new_screen)
    }

    /// The words OK was refused with, if it was (`None`: it was not, or the dialog is closed). For tests and agents.
    pub fn options_dialog_error(&self) -> Option<&str> {
        self.ui.options_dialog.as_ref().and_then(OptionsDialog::refusal)
    }

    /// What the Save page's check box and box of minutes show now (`None`: the dialog is closed). For tests and agents.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn options_dialog_recovery(&self) -> Option<(bool, String)> {
        self.ui.options_dialog.as_ref().map(|d| d.recovery.shown())
    }

    /// The editing languages the dialog shows now, the preferred one first (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_editing_languages(&self) -> Option<Vec<String>> {
        self.ui.options_dialog.as_ref().map(|d| d.language.editing.languages_shown().to_vec())
    }

    /// What the dialog's box "Show this number of Recent Documents" shows now (`None`: the dialog is closed). For tests and agents.
    pub fn options_dialog_recent_text(&self) -> Option<String> {
        self.ui.options_dialog.as_ref().map(|d| d.recent.clone())
    }
}
