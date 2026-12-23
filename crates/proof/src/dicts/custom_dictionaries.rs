//! The custom dictionaries that are read, in the order the person keeps them.

use std::collections::HashSet;

use diacraft_doc::lang::Tag;

use super::{Dictionary, MAX_DICTIONARIES, WordList, word_key};

/// The custom dictionaries that are read, in the order the person keeps them.
#[derive(Debug, Default)]
pub struct CustomDictionaries {
    lists: Vec<Loaded>,
}

#[derive(Debug)]
struct Loaded {
    entry: Dictionary,
    keys: HashSet<String>,
}

impl CustomDictionaries {
    /// Takes the words of `list` as the dictionary `entry`. `false` when [`MAX_DICTIONARIES`] are held already.
    pub fn add(&mut self, entry: Dictionary, list: &WordList) -> bool {
        if self.lists.len() >= MAX_DICTIONARIES {
            return false;
        }
        let keys = list.words().map(word_key).collect();
        self.lists.push(Loaded { entry, keys });
        true
    }

    /// The count of dictionaries held.
    pub fn len(&self) -> usize {
        self.lists.len()
    }

    /// Whether none is held.
    pub fn is_empty(&self) -> bool {
        self.lists.is_empty()
    }

    /// The entries, in order.
    pub fn entries(&self) -> impl Iterator<Item = &Dictionary> {
        self.lists.iter().map(|loaded| &loaded.entry)
    }

    /// Whether `word` is in a dictionary that serves a run in `language`.
    pub fn contains(&self, word: &str, language: &Tag) -> bool {
        let mut key = None;
        self.lists.iter().filter(|loaded| serves(&loaded.entry.language, language)).any(|loaded| {
            let key = key.get_or_insert_with(|| word_key(word));
            loaded.keys.contains(key.as_str())
        })
    }
}

/// Whether a dictionary for `language` (`all`, or a tag) serves a run in `run`: the tag itself, and any tag that extends it (`en` serves `en-US` and `en-GB`;
/// `en-US` serves `en-US` alone). Case is not looked at.
pub fn serves(language: &str, run: &Tag) -> bool {
    if language.eq_ignore_ascii_case(diacraft_prefs::ALL_LANGUAGES) {
        return true;
    }
    let run = run.as_str();
    match run.get(..language.len()) {
        Some(head) if head.eq_ignore_ascii_case(language) => matches!(run.as_bytes().get(language.len()), None | Some(b'-')),
        _ => false,
    }
}
