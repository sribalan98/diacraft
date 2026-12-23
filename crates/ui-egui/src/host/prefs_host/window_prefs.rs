//! What the window keeps in `config.toml`: the engine's sections and its own.

use diacraft_engine::prefs::{EnginePrefs, Prefs, SCHEMA_VERSION, Settings};
use serde::{Deserialize, Serialize};

use super::InterfacePrefs;

/// What the window keeps in `config.toml`: the engine's sections and its own.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowPrefs {
    /// `[proofing]`, `[autocorrect]` and `[language]`, as the command line and the MCP server read them.
    #[serde(flatten)]
    pub engine: EnginePrefs,
    /// `[interface]`: the window's own settings.
    pub interface: InterfacePrefs,
}

impl Settings for WindowPrefs {
    const APP_ID: &'static str = EnginePrefs::APP_ID;
    const SCHEMA_VERSION: u32 = SCHEMA_VERSION;
}

impl Prefs for WindowPrefs {
    fn engine(&self) -> &EnginePrefs {
        &self.engine
    }

    fn engine_mut(&mut self) -> &mut EnginePrefs {
        &mut self.engine
    }

    fn sanitize(&mut self) -> Vec<String> {
        // The engine's sections are brought into range here, and then the window's own: a field of the window's that needs a bound adds its check to `InterfacePrefs`.
        let mut notes = self.engine.bring_into_range();
        notes.extend(self.interface.bring_into_range());
        notes
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/host/prefs_host/window_prefs/tests.rs"]
mod tests;
