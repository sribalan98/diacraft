//! What the open Snap & Glue dialog shows, as the tests read it, behind the `test-support` feature: its boxes, sliders and message. They read the
//! dialog's draft, which is the dialog's own.

use diacraft_engine::snap::STRENGTHS;

use super::option;
use crate::app::DiacraftApp;
use crate::test_support::dialogs::boxed_options;

impl DiacraftApp {
    /// What the dialog's box for the option `name` shows now (`None`: the dialog is closed, or has no such box). For tests and agents.
    pub fn snap_dialog_shows(&self, name: &str) -> Option<bool> {
        let dialog = self.ui.snap_dialog.as_ref()?;
        boxed_options().contains(&name).then(|| option(&dialog.draft, name))
    }

    /// The number the dialog's slider for the strength `name` (`strength_grid`) shows now, as `snap.settings` names it (`None`: the dialog is closed, or has no such row). For
    /// tests and agents.
    pub fn snap_dialog_strength(&self, name: &str) -> Option<u16> {
        let dialog = self.ui.snap_dialog.as_ref()?;
        Some(dialog.draft.strength.get(STRENGTHS.iter().position(|d| d.name == name)?))
    }

    /// What the dialog's box of isometric angles says now (`None`: the dialog is closed). For tests and agents.
    pub fn snap_dialog_angles(&self) -> Option<&str> {
        self.ui.snap_dialog.as_ref().map(|d| d.angles.as_str())
    }

    /// Why the dialog's OK was refused, while it stays open (`None`: it was not, or the dialog is closed).
    pub fn snap_dialog_error(&self) -> Option<&str> {
        self.ui.snap_dialog.as_ref().and_then(|d| d.error.as_deref())
    }
}
