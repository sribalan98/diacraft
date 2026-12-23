//! The person's settings: the one store of the window, the command line and the MCP server.
//!
//! `config.toml` holds a `[section]` for each area and is saved by craft-settings, atomically and with a backup (`config.toml.bak`); the
//! proofing files lie beside it. `docs/architecture.md`, "The person's settings", gives the folders, the browser's keys, `DIACRAFT_NO_PREFS`
//! and `DIACRAFT_CONFIG_DIR`. [`EnginePrefs`] holds the sections the engine reads, so the command line and the MCP server read what the window
//! does; each program opens a [`Profile`] of its own type on the same file, and craft-settings merges key by key and keeps the keys a type
//! does not know. A key is added by a field of a section, or a section of a type that implements [`Prefs`]: no list of keys is kept ([`diff`]).
//!
//! The list of recent drawings ([`RecentStore`]) is kept apart. Every file and list is hostile input ([`MAX_CONFIG_BYTES`], [`FileName`],
//! [`EnginePrefs::bring_into_range`]), and what is wrong is said once in the [`Report`] of opening; the app never stops for it.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod my_shapes;
pub mod recent;
pub mod words;

mod change;
#[cfg(not(target_arch = "wasm32"))]
mod dictionaries_dir;
#[cfg(not(target_arch = "wasm32"))]
mod disk;
mod files;
mod host;
mod locale;
mod profile;
mod safe;
mod sections;
mod text;
mod written;

pub use change::{Change, MAX_CHANGES, changes_json, diff};
pub use craft_settings::Settings;
#[cfg(not(target_arch = "wasm32"))]
pub use craft_settings::{Location, Probe};
#[cfg(not(target_arch = "wasm32"))]
pub use dictionaries_dir::{dictionaries_dir, dictionaries_dir_from_env};
#[cfg(not(target_arch = "wasm32"))]
pub use disk::{NO_PREFS, OpenOptions, location_for};
pub use files::{Edit, FileHost, FileKind, FileName, MAX_STEM_CHARS, PrefsError};
pub use host::{MEMORY_FILES_BYTES, MemoryHost, PrefsHost};
pub use locale::{LocaleSource, MAX_TAG_BYTES, canonical_tag, tag_of_locale};
#[cfg(not(target_arch = "wasm32"))]
pub use my_shapes::{
    DesktopStore, MyShapesOptions, MyShapesPlace, MyShapesReport, MyShapesRule, my_shapes_dir, open_desktop, open_from_env as open_my_shapes_from_env,
};
pub use my_shapes::{KeptIn, MemoryStore, MyShapesError, MyShapesFile, MyShapesName, MyShapesStore};
pub use profile::{Profile, ProfileChange, Report, Tick};
#[cfg(not(target_arch = "wasm32"))]
pub use recent::disk::{Os, RecentOptions, RecentPlace, RecentReport, RecentRule, recent_dir};
pub use recent::{RecentEntry, RecentError, RecentStore, RecentTick};
pub use sections::{
    ALL_LANGUAGES, AutoCorrectExceptions, AutoCorrectPrefs, DEFAULT_LANGUAGE, DictionaryEntry, EnginePrefs, LanguagePrefs, MAX_DICTIONARIES,
    MAX_DICTIONARY_NAME_CHARS, MAX_EDITING_LANGUAGES, MAX_EXCEPTION_CHARS, MAX_EXCEPTIONS, Prefs, ProofingPrefs, ThemesPrefs,
};
pub use words::{MAX_DICT_FILE_BYTES, MAX_WORD_CHARS, MAX_WORDS, WordError, WordFile};
pub use written::written;

pub(crate) use safe::shown;

/// The version of `config.toml`'s layout every program of DiaCraft writes. A program that finds a larger one in the file leaves it as it is.
pub const SCHEMA_VERSION: u32 = 1;

/// The most bytes of `config.toml`: a file past it is not settings and is moved aside unread (the real file is a few kilobytes).
pub const MAX_CONFIG_BYTES: usize = 1 << 20;

/// The most top-level keys of `config.toml` (sections and keys of its own): the file has a handful, and craft-settings tries each key it finds against the type, so a file of
/// a hundred thousand is not read.
pub const MAX_TOP_KEYS: usize = 256;

/// How many top-level keys `text` has when it parses and has more than [`MAX_TOP_KEYS`]; `None` for any other text (one that does not parse is for the reader to say).
pub(crate) fn too_many_keys(text: &str) -> Option<usize> {
    let doc = craft_settings::document::parse(text).ok()?;
    let keys = doc.iter().count();
    (keys > MAX_TOP_KEYS).then_some(keys)
}

/// What to tell the person about a file with more keys than settings have: `has` is `config.toml has` or `the settings have`.
pub(crate) fn many_keys_note(has: &str, keys: usize) -> String {
    format!("{has} {keys} top-level keys, more than the {MAX_TOP_KEYS} settings may have")
}

/// What to tell the person about a file from a newer build.
pub(crate) fn newer_note(file: u32, app: u32) -> String {
    format!("config.toml was written by a newer DiaCraft (settings version {file}; this one reads {app}); it is shown and left as it is")
}
#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/prefs/test_support.rs"]
pub mod test_support;
