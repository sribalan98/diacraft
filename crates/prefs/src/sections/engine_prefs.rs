//! The engine's sections of `config.toml`.

use craft_settings::Settings;
use serde::{Deserialize, Serialize};

use super::{AutoCorrectPrefs, LanguagePrefs, Prefs, ProofingPrefs, ThemesPrefs};

/// The engine's sections of `config.toml`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnginePrefs {
    pub proofing: ProofingPrefs,
    pub autocorrect: AutoCorrectPrefs,
    pub language: LanguagePrefs,
    pub themes: ThemesPrefs,
}

impl EnginePrefs {
    /// Brings every section into range (see the module); says what it changed. What it says is empty for values already in range, so saying it twice says it once.
    pub fn bring_into_range(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        notes.extend(self.proofing.bring_into_range());
        notes.extend(self.autocorrect.bring_into_range());
        notes.extend(self.language.bring_into_range());
        notes
    }
}

impl Settings for EnginePrefs {
    const APP_ID: &'static str = "diacraft";
    const SCHEMA_VERSION: u32 = crate::SCHEMA_VERSION;
}

impl Prefs for EnginePrefs {
    fn engine(&self) -> &EnginePrefs {
        self
    }

    fn engine_mut(&mut self) -> &mut EnginePrefs {
        self
    }
}
