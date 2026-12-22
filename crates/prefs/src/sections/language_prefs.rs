//! `[language]`: the person's editing languages.

use serde::{Deserialize, Serialize};

use crate::locale::{canonical_tag, tag_of_locale};

/// The most editing languages a person has.
pub const MAX_EDITING_LANGUAGES: usize = 32;

/// The language the programs read for a profile that has decided none ([`LanguagePrefs::preferred`]): it is read and never stored.
pub const DEFAULT_LANGUAGE: &str = "en-US";

/// `[language]`: the person's editing languages.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LanguagePrefs {
    /// Language tags, the first the preferred one. Empty while nothing has decided it: opening a profile fills it from the system's language, and **a system that names none (`C`,
    /// `POSIX`, no language variable) leaves it empty**, so that nothing is stored and a later run under a real locale decides ([`LanguagePrefs::preferred`] is `en-US` meanwhile).
    pub editing: Vec<String>,
}

impl LanguagePrefs {
    /// The editing languages of a profile that has none, taken from the system: its language, or **none** when it names none. `locale` is what the
    /// system says, in the POSIX or BCP 47 spelling (`de_DE.UTF-8`, `zh-Hans-CN`); `C`, `POSIX`, nothing and what is not a language give an empty list and not `en-US`: `en-US` saved
    /// by a first run under `LANG=C` would stay for good and a run under a real locale would never decide. A program that needs a language meanwhile reads [`LanguagePrefs::preferred`].
    pub fn default_for(locale: Option<&str>) -> LanguagePrefs {
        LanguagePrefs { editing: locale.and_then(tag_of_locale).into_iter().collect() }
    }

    /// The preferred editing language: the first, or `en-US` for a value with none.
    pub fn preferred(&self) -> &str {
        self.editing.first().map_or(DEFAULT_LANGUAGE, String::as_str)
    }

    /// Keeps the tags that are language tags, in canonical case, once each, at most `MAX_EDITING_LANGUAGES`.
    pub(super) fn bring_into_range(&mut self) -> Vec<String> {
        let before = self.editing.len();
        let mut kept: Vec<String> = Vec::with_capacity(before.min(MAX_EDITING_LANGUAGES));
        for tag in std::mem::take(&mut self.editing) {
            if let Some(tag) = canonical_tag(&tag)
                && kept.len() < MAX_EDITING_LANGUAGES
                && !kept.contains(&tag)
            {
                kept.push(tag);
            }
        }
        let mut notes = Vec::new();
        if kept.len() < before {
            notes.push(format!(
                "editing languages dropped: {} (not a language tag, repeated, or past the {MAX_EDITING_LANGUAGES} that DiaCraft keeps)",
                before - kept.len()
            ));
        }
        self.editing = kept;
        notes
    }
}
