//! What the dialogs' tests ask that needs nothing private to a dialog's file: which question is on the screen, and the options the Snap & Glue
//! dialog has a box for.

use crate::app::DiacraftApp;
use crate::dialogs::snap::{EXTENSIONS, GLUE_SWITCH, GLUE_TO, SNAP_SWITCH, SNAP_TO};

impl DiacraftApp {
    /// Whether the question about replacing a file that is there (a name the window gave a file type to) is on the screen.
    pub fn replace_prompt_open(&self) -> bool {
        self.saving.replacing.is_some()
    }

    /// Whether the question about a file that changed on the disk is on the screen.
    pub fn changed_prompt_open(&self) -> bool {
        self.saving.changed.is_some()
    }

    /// Whether the question about a macro project the type chosen cannot hold ("Leave the macros out?") is on the screen.
    pub fn macros_prompt_open(&self) -> bool {
        self.saving.macros.is_some()
    }
}

/// Every option the dialog has a box for: all of `snap.settings` but the dynamic grid, which is the Visual Aids group's.
pub fn boxed_options() -> Vec<&'static str> {
    let mut all = vec![SNAP_SWITCH.0, GLUE_SWITCH.0];
    all.extend(SNAP_TO.iter().chain(GLUE_TO).chain(EXTENSIONS).map(|(name, _)| *name));
    all
}
