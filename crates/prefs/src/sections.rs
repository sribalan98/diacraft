//! The sections of `config.toml` the engine owns: proofing, AutoCorrect, the editing languages and the theme setting, each with its defaults and caps.
//!
//! **A key is added by adding a field.** Every struct has `#[serde(default)]`, so a file without the key reads as the default, and a file with keys this build does not know keeps them
//! (craft-settings merges key by key). The store (`profile.rs`) holds no list of keys. A value that does not fit a section's types resets that section alone and says so.
//!
//! **Nothing here is trusted.** `config.toml` is a file a person, a program or an attacker can write: [`EnginePrefs::bring_into_range`] caps every list, drops every entry that is not what it
//! must be (a file name that leaves its folder, a tag that is not a language tag, an empty or very long word) and says, in words for the person, what it did.

mod auto_correct_prefs;
mod dictionary_entry;
mod engine_prefs;
mod language_prefs;
mod proofing_prefs;
mod themes_prefs;

pub use auto_correct_prefs::{AutoCorrectExceptions, AutoCorrectPrefs, MAX_EXCEPTION_CHARS, MAX_EXCEPTIONS};
pub use dictionary_entry::DictionaryEntry;
pub use engine_prefs::EnginePrefs;
pub use language_prefs::{DEFAULT_LANGUAGE, LanguagePrefs, MAX_EDITING_LANGUAGES};
pub use proofing_prefs::{MAX_DICTIONARIES, MAX_DICTIONARY_NAME_CHARS, ProofingPrefs};
pub use themes_prefs::ThemesPrefs;

use craft_settings::Settings;

/// What a dictionary's `language` says for every language.
pub const ALL_LANGUAGES: &str = "all";

/// What a program that keeps the person's settings knows of them: the sections of the engine. The window's type holds these and its own; the command line's is these alone.
///
/// A type that holds the engine's sections implements [`Prefs`] and the store works on it with no other change.
pub trait Prefs: Settings {
    /// The engine's sections.
    fn engine(&self) -> &EnginePrefs;

    /// The engine's sections, to change.
    fn engine_mut(&mut self) -> &mut EnginePrefs;

    /// Brings every value into range, and says, in words for the person, what it changed. A type with sections of its own overrides this to bring those in too and calls
    /// [`EnginePrefs::bring_into_range`] for the engine's.
    fn sanitize(&mut self) -> Vec<String> {
        self.engine_mut().bring_into_range()
    }
}
