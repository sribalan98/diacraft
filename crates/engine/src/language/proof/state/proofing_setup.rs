//! The person's settings as a host gives them to a session.

use diacraft_prefs::{FileKind, Prefs, Profile, ProofingPrefs};
use std::path::PathBuf;

/// The person's settings as a host gives them to a session.
#[derive(Clone, Debug, Default)]
pub struct ProofingSetup {
    pub options: ProofingPrefs,
    /// The bytes of each custom dictionary file the person has, by its file name.
    pub files: Vec<(String, Vec<u8>)>,
    /// The folder for the Hunspell pairs the person adds.
    pub person_dictionaries: Option<PathBuf>,
    /// The folder of the dictionary packs that ship with the program.
    pub shipped_dictionaries: Option<PathBuf>,
}

impl ProofingSetup {
    /// The options and the word lists of `profile`; a list that cannot be read is left out, and the person is told when a command reads it again. The folders are the
    /// host's to name.
    pub fn from_profile<T: Prefs>(profile: &Profile<T>) -> ProofingSetup {
        let options = profile.get().engine().proofing.clone();
        let mut listed = profile.list_files(FileKind::Dictionary).unwrap_or_default();
        listed.sort_by_key(|file| !options.dictionaries.iter().any(|entry| entry.file == file.file()));
        let files = listed
            .into_iter()
            // At most the lists a person keeps and as many again that are no longer listed.
            .take(2 * diacraft_prefs::MAX_DICTIONARIES)
            .filter_map(|file| profile.read_file(&file).ok().flatten().map(|bytes| (file.file(), bytes)))
            .collect();
        ProofingSetup { options, files, person_dictionaries: None, shipped_dictionaries: None }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/language/proof/state/proofing_setup/tests.rs"]
mod tests;
