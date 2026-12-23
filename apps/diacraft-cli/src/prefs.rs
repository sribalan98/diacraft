//! The command line's settings: the person's profile, opened for the commands that run a session of this process, and saved when the command ends.
//!
//! `run` and `mcp` in a session of their own open the window's `config.toml` through the engine's `Profile<EnginePrefs>`: the command line
//! holds the engine's sections and keeps the window's keys as they are. `mcp --connect` drives the window's session and its settings, and
//! the other commands open none. A session kept to automation folders reads the settings and keeps every change in memory only.
//! `DIACRAFT_NO_PREFS`, `DIACRAFT_CONFIG_DIR` and the notes on standard error are in `docs/cli.md`, "The settings".
//!
//! The session is given the editing languages, the proofing settings and Apply Theme to New Shapes. A proofing change is saved as it is
//! made ([`sink_of`]), so a server its client kills loses none; [`close`] saves the languages and the theme setting the session left.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use diacraft_engine::prefs::{EnginePrefs, LocaleSource, Profile, ThemesPrefs, dictionaries_dir_from_env};
use diacraft_engine::proof::{ProfileSink, ProofingSetup, installed_packs_dir};

use crate::args::{Action, Mode};

/// What a session of this process takes from the person's settings and, for the theme settings, leaves in them.
#[derive(Default)]
pub struct Person {
    pub themes: ThemesPrefs,
    /// The editing languages a new drawing is made in, the first of them (none for a run with no profile).
    pub languages: Vec<String>,
    /// The proofing options, word lists and dictionary folders (the defaults for a run with no profile).
    pub proofing: ProofingSetup,
    /// Where each change of them is saved (none for a run with no profile).
    pub sink: Option<ProfileSink>,
    /// What a command of the session left the editing languages as, when one changed them.
    pub changed_languages: Option<Vec<String>>,
}

/// The profile of a process, shared by the session's saves and the end of the command.
pub type Shared = Arc<Mutex<Profile<EnginePrefs>>>;

/// Whether `action` runs a session of this process, which reads the person's settings.
pub fn wants_profile(action: &Action) -> bool {
    matches!(action, Action::Run(_) | Action::Mcp(Mode::Headless | Mode::Auto))
}

/// The profile of this process's environment, and what is wrong with it, one sentence each, for standard error.
pub fn open() -> (Shared, Vec<String>) {
    let (profile, report) = Profile::<EnginePrefs>::open_from_env();
    (Arc::new(Mutex::new(profile)), report.notes)
}

/// Saves each change of the proofing settings at once: in `profile`, or when `rooted` in a profile in memory only, so that a session kept to automation folders writes none of
/// the person's settings.
pub fn sink_of(profile: Shared, rooted: bool) -> ProfileSink {
    let profile = if rooted {
        let mut memory = Profile::<EnginePrefs>::in_memory(LocaleSource::Fixed(None));
        let settings = {
            let profile = profile.lock().unwrap_or_else(PoisonError::into_inner);
            profile.get().clone()
        };
        memory.update(|p| *p = settings);
        Arc::new(Mutex::new(memory))
    } else {
        profile
    };
    Arc::new(move |change| {
        let mut profile = profile.lock().unwrap_or_else(PoisonError::into_inner);
        profile.save_change(change).map_err(|e| e.to_string())?;
        profile.flush().map_err(|e| e.to_string())
    })
}

/// What a command's session starts with: the profile's, or the defaults for a command that opened none. `rooted` keeps the settings changes in memory only.
pub fn person_of(shared: Option<&Shared>, rooted: bool) -> Person {
    person_with(shared, dictionaries_dir_from_env(), rooted)
}

/// [`person_of`] with the folder of the dictionaries the person adds, when the settings are kept.
fn person_with(shared: Option<&Shared>, dictionaries: Option<PathBuf>, rooted: bool) -> Person {
    let Some(shared) = shared else { return Person::default() };
    let (themes, languages, proofing) = {
        let profile = shared.lock().unwrap_or_else(PoisonError::into_inner);
        let mut proofing = ProofingSetup::from_profile(&*profile);
        proofing.person_dictionaries = dictionaries.filter(|_| profile.is_persistent());
        // The packs a download holds beside the program are read whether or not the person's settings are kept.
        proofing.shipped_dictionaries = installed_packs_dir();
        (profile.get().themes.clone(), profile.session_languages(), proofing)
    };
    Person { themes, languages, proofing, sink: Some(sink_of(Arc::clone(shared), rooted)), changed_languages: None }
}

/// Saves the profile as the command ends, with the theme settings and the editing languages as the command left them: what could not be saved is said, a profile that was read-only
/// is not told of again (it was told of when it opened). A session kept to automation folders saves nothing.
pub fn close(shared: &Shared, themes: ThemesPrefs, languages: Option<Vec<String>>, rooted: bool) -> Option<String> {
    if rooted {
        return None;
    }
    let mut profile = shared.lock().unwrap_or_else(PoisonError::into_inner);
    if profile.get().themes != themes {
        profile.update(|p| p.themes = themes);
    }
    if let Some(languages) = languages {
        profile.update(|p| p.language.editing = languages);
    }
    match profile.flush() {
        Ok(()) | Err(diacraft_engine::prefs::PrefsError::ReadOnly(_)) => None,
        Err(e) => Some(format!("the settings were not saved: {e}")),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/prefs/tests.rs"]
mod tests;
