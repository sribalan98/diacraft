//! `[autocorrect]`: the options of AutoCorrect and AutoFormat As You Type, all on at first (the owner, O3).

use serde::{Deserialize, Serialize};

/// The most entries of each AutoCorrect exception list.
pub const MAX_EXCEPTIONS: usize = 1_000;

/// The most characters of an exception (typed text of at most 64 characters).
pub const MAX_EXCEPTION_CHARS: usize = 64;

/// `[autocorrect]`: the options of AutoCorrect and AutoFormat As You Type, all on at first (the owner, O3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoCorrectPrefs {
    pub two_initial_capitals: bool,
    pub sentence_capitals: bool,
    pub day_names: bool,
    pub caps_lock: bool,
    pub replace_text: bool,
    pub use_suggestions: bool,
    pub smart_quotes: bool,
    pub fractions: bool,
    pub arrows_and_faces: bool,
    pub exceptions: AutoCorrectExceptions,
}

/// `[autocorrect.exceptions]`: the person's own entries of the two exception lists, added to the lists AutoCorrect carries.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoCorrectExceptions {
    /// Words that keep two initial capitals (`IDs`).
    pub initial_caps: Vec<String>,
    /// Abbreviations after which no sentence ends, so the next word keeps its case (`e.g.`).
    pub first_letter: Vec<String>,
}

impl AutoCorrectPrefs {
    pub(super) fn bring_into_range(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        for (list, name) in [(&mut self.exceptions.initial_caps, "initial caps"), (&mut self.exceptions.first_letter, "first letter")] {
            let before = list.len();
            let mut kept: Vec<String> = Vec::with_capacity(before.min(MAX_EXCEPTIONS));
            for entry in std::mem::take(list) {
                let entry = entry.trim();
                let fit =
                    !entry.is_empty() && entry.chars().count() <= MAX_EXCEPTION_CHARS && !entry.chars().any(|c| c.is_control() || c.is_whitespace());
                if fit && kept.len() < MAX_EXCEPTIONS && !kept.iter().any(|k| k == entry) {
                    kept.push(entry.to_owned());
                }
            }
            if kept.len() < before {
                notes.push(format!(
                    "AutoCorrect {name} exceptions dropped: {} (empty, longer than {MAX_EXCEPTION_CHARS} characters, with a space, repeated, or past the {MAX_EXCEPTIONS} that DiaCraft keeps)",
                    before - kept.len()
                ));
            }
            *list = kept;
        }
        notes
    }
}

impl Default for AutoCorrectPrefs {
    fn default() -> Self {
        AutoCorrectPrefs {
            two_initial_capitals: true,
            sentence_capitals: true,
            day_names: true,
            caps_lock: true,
            replace_text: true,
            use_suggestions: true,
            smart_quotes: true,
            fractions: true,
            arrows_and_faces: true,
            exceptions: AutoCorrectExceptions::default(),
        }
    }
}
