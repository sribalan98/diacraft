//! `[proofing]`: the options of the Spelling checks and the list of custom dictionaries.

use serde::{Deserialize, Serialize};

use super::{ALL_LANGUAGES, DictionaryEntry};
use crate::files::{FileKind, FileName};
use crate::locale::canonical_tag;

/// The most custom dictionaries a person has.
pub const MAX_DICTIONARIES: usize = 32;

/// The most characters of a dictionary's name.
pub const MAX_DICTIONARY_NAME_CHARS: usize = 64;

/// `[proofing]`: the options of the Spelling checks and the list of custom dictionaries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProofingPrefs {
    /// Check spelling as you type: marks while text is edited (on).
    pub check_as_you_type: bool,
    /// Hide spelling errors: the marks are not drawn, the check still runs (off).
    pub hide_errors: bool,
    /// Ignore words in UPPERCASE (on).
    pub ignore_uppercase: bool,
    /// Ignore words that contain numbers (on).
    pub ignore_numbers: bool,
    /// Ignore Internet and file addresses (on).
    pub ignore_internet: bool,
    /// Flag repeated words (on).
    pub flag_repeated: bool,
    /// Suggest from the main dictionary only: custom dictionaries are not used (off).
    pub main_dictionary_only: bool,
    /// Check grammar, the DiaCraft extra (off).
    pub grammar: bool,
    /// The custom dictionaries, in the order the person keeps them. None until the first Add, which makes `Custom.dic`.
    pub dictionaries: Vec<DictionaryEntry>,
}

impl ProofingPrefs {
    /// Drops the dictionaries that name a file outside the folder or the same file twice, keeps `MAX_DICTIONARIES`, gives each a name and a language, and keeps one default.
    pub(super) fn bring_into_range(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        let (mut unfit, mut repeated, mut unknown_language) = (0_usize, 0_usize, 0_usize);
        let mut seen: Vec<String> = Vec::new();
        let mut kept: Vec<DictionaryEntry> = Vec::new();
        let mut past = 0_usize;
        for mut entry in std::mem::take(&mut self.dictionaries) {
            // A list of a hundred thousand is not looked at past the cap: each entry would be checked against the ones kept.
            if kept.len() >= MAX_DICTIONARIES {
                past += 1;
                continue;
            }
            let Ok(file) = FileName::new(FileKind::Dictionary, &entry.file) else {
                unfit += 1;
                continue;
            };
            let key = file.file().to_lowercase();
            if seen.contains(&key) {
                repeated += 1;
                continue;
            }
            seen.push(key);
            entry.file = file.file();
            entry.name = clean_name(&entry.name, &file);
            match language_of(&entry.language) {
                Some(language) => entry.language = language,
                None => {
                    unknown_language += 1;
                    entry.language = ALL_LANGUAGES.to_owned();
                }
            }
            kept.push(entry);
        }
        let mut have_default = false;
        for entry in &mut kept {
            if entry.default && have_default {
                entry.default = false;
            }
            have_default |= entry.default;
        }
        if let (false, Some(first)) = (have_default, kept.first_mut()) {
            first.default = true;
        }
        self.dictionaries = kept;
        if unfit > 0 {
            notes.push(format!("dictionaries dropped: {unfit} (a file name that is not a plain dictionary file name)"));
        }
        if repeated > 0 {
            notes.push(format!("dictionaries dropped: {repeated} (a file that another dictionary already names)"));
        }
        if past > 0 {
            notes.push(format!("dictionaries dropped: {past} (past the {MAX_DICTIONARIES} that DiaCraft keeps)"));
        }
        if unknown_language > 0 {
            notes.push(format!("dictionaries now serving all languages: {unknown_language} (a language that is not a language tag)"));
        }
        notes
    }
}

impl Default for ProofingPrefs {
    fn default() -> Self {
        ProofingPrefs {
            check_as_you_type: true,
            hide_errors: false,
            ignore_uppercase: true,
            ignore_numbers: true,
            ignore_internet: true,
            flag_repeated: true,
            main_dictionary_only: false,
            grammar: false,
            dictionaries: Vec::new(),
        }
    }
}

/// The name a dictionary is shown by: its own, without control characters and cut, or the file's name.
fn clean_name(name: &str, file: &FileName) -> String {
    let clean: String = name.chars().filter(|c| !c.is_control()).take(MAX_DICTIONARY_NAME_CHARS).collect();
    let clean = clean.trim();
    if clean.is_empty() { file.stem().to_owned() } else { clean.to_owned() }
}

/// `all` for `all` or nothing, else the tag in canonical case; `None` for what is neither.
fn language_of(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.eq_ignore_ascii_case(ALL_LANGUAGES) { Some(ALL_LANGUAGES.to_owned()) } else { canonical_tag(text) }
}
