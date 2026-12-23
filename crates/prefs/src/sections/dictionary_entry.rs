//! One custom dictionary: a file of words in `proofing/dictionaries/` and the languages it serves.

use serde::{Deserialize, Serialize};

use super::ALL_LANGUAGES;

/// One custom dictionary: a file of words in `proofing/dictionaries/` and the languages it serves.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DictionaryEntry {
    /// What the dialogs call it.
    pub name: String,
    /// The file, a plain name ending in `.dic` ([`FileName`](crate::FileName)).
    pub file: String,
    /// `all`, or a language tag (`en` serves `en-US` and `en-GB`, `en-US` serves `en-US` alone).
    pub language: String,
    /// The dictionary Add and Add to Dictionary write to. One of the list.
    pub default: bool,
}

impl Default for DictionaryEntry {
    fn default() -> Self {
        DictionaryEntry { name: String::new(), file: String::new(), language: ALL_LANGUAGES.to_owned(), default: false }
    }
}
