//! The person's custom dictionaries as the commands change them and the proofing options.
//!
//! Every change is made to what the session holds and recorded for the host to save. A dictionary is named by its name or its file. **The first Add makes `Custom.dic`**,
//! for all languages, when there is none. Removing a dictionary from the list leaves its file as it is.

use diacraft_prefs::{
    ALL_LANGUAGES, DictionaryEntry, FileKind, FileName, MAX_DICTIONARIES, MAX_DICTIONARY_NAME_CHARS, ProfileChange, ProofingPrefs, WordFile,
};
use diacraft_proof::dicts::{check_word, word_key};

use super::Proofing;
use crate::draw::Problem;

/// The name of the dictionary the first Add makes.
const FIRST_NAME: &str = "Custom";
/// The name of a dictionary file when the dictionary's own name makes none.
const PLAIN_STEM: &str = "Dictionary";
/// The most names tried for a file that is free.
const MOST_TRIES: usize = 2 * MAX_DICTIONARIES;

/// One dictionary as a list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DictionaryInfo {
    pub name: String,
    pub file: String,
    pub language: String,
    pub default: bool,
    pub words: usize,
}

/// What a change did: the dictionary it was made to, whether anything changed, and why it is not saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    pub dictionary: String,
    pub changed: bool,
    pub unsaved: Option<String>,
}

impl Proofing {
    /// The options as they are.
    pub(crate) fn options(&self) -> &ProofingPrefs {
        &self.options
    }

    /// Changes the options with `change`, and records it when something differs.
    pub(crate) fn set_options(&mut self, change: impl FnOnce(&mut ProofingPrefs)) -> Changed {
        let mut next = self.options.clone();
        change(&mut next);
        if next == self.options {
            return Changed::default();
        }
        self.options = next;
        self.custom = None;
        let unsaved = self.save_list().err();
        Changed { dictionary: String::new(), changed: true, unsaved }
    }

    fn save_list(&mut self) -> Result<(), String> {
        let change = ProfileChange::Proofing(Box::new(self.options.clone()));
        self.record(change)
    }

    /// The dictionaries, in the order the person keeps them.
    pub(crate) fn dictionaries(&self) -> Vec<DictionaryInfo> {
        self.options
            .dictionaries
            .iter()
            .map(|entry| DictionaryInfo {
                name: entry.name.clone(),
                file: entry.file.clone(),
                language: entry.language.clone(),
                default: entry.default,
                words: self.files.get(&entry.file).map_or(0, |list| list.words().count()),
            })
            .collect()
    }

    /// The place of the dictionary `which` names, by name or file in any case, or the default one for none.
    fn place(&self, which: Option<&str>) -> Result<usize, Problem> {
        let list = &self.options.dictionaries;
        match which {
            None => {
                list.iter().position(|d| d.default).or_else(|| (!list.is_empty()).then_some(0)).ok_or_else(|| {
                    Problem::failed("there is no custom dictionary: dictionary.new makes one, and dictionary.add_word makes Custom.dic")
                })
            }
            Some(which) => {
                let key = word_key(which);
                list.iter()
                    .position(|d| word_key(&d.name) == key || word_key(&d.file) == key)
                    .ok_or_else(|| Problem::bad(format!("there is no custom dictionary named `{}`", crate::error::shown(which))))
            }
        }
    }

    fn entry(&self, which: Option<&str>) -> Result<DictionaryEntry, Problem> {
        let place = self.place(which)?;
        self.options.dictionaries.get(place).cloned().ok_or_else(|| Problem::failed("the dictionary went away"))
    }

    fn file_of(entry: &DictionaryEntry) -> Result<FileName, Problem> {
        FileName::new(FileKind::Dictionary, &entry.file).map_err(refused)
    }

    /// The words of `which`, and the dictionary's name: with no `which` and no dictionary yet, no name and no words.
    pub(crate) fn words_of(&self, which: Option<&str>) -> Result<(Option<String>, Vec<String>, usize), Problem> {
        if which.is_none() && self.options.dictionaries.is_empty() {
            return Ok((None, Vec::new(), 0));
        }
        let entry = self.entry(which)?;
        let list = self.files.get(&entry.file);
        let words = list.map_or_else(Vec::new, |list| list.words().map(str::to_owned).collect());
        Ok((Some(entry.name), words, list.map_or(0, WordFile::skipped)))
    }

    /// Makes `Custom.dic` when no dictionary is listed, and records the list. Why it is not saved.
    fn first_dictionary(&mut self) -> Option<String> {
        if !self.options.dictionaries.is_empty() {
            return None;
        }
        let file = format!("{FIRST_NAME}.dic");
        self.options.dictionaries.push(DictionaryEntry { name: FIRST_NAME.to_owned(), file, language: ALL_LANGUAGES.to_owned(), default: true });
        self.save_list().err()
    }

    /// Adds `word` to `which`, or to the default dictionary.
    pub(crate) fn add_word(&mut self, which: Option<&str>, word: &str) -> Result<Changed, Problem> {
        let word = check_word(word).map_err(refused)?.to_owned();
        let listed = if which.is_none() { self.first_dictionary() } else { None };
        let entry = self.entry(which)?;
        let file = Self::file_of(&entry)?;
        let list = self.files.entry(entry.file.clone()).or_default();
        let changed = list.add(&word).map_err(refused)?;
        let mut unsaved = listed;
        if changed {
            self.words_changed();
            unsaved = self.record(ProfileChange::AddWord { file, word }).err().or(unsaved);
        }
        Ok(Changed { dictionary: entry.name, changed, unsaved })
    }

    /// Removes `word` from `which`, or from the default dictionary.
    pub(crate) fn remove_word(&mut self, which: Option<&str>, word: &str) -> Result<Changed, Problem> {
        let word = check_word(word).map_err(refused)?.to_owned();
        let entry = self.entry(which)?;
        let file = Self::file_of(&entry)?;
        let changed = self.files.get_mut(&entry.file).is_some_and(|list| list.remove(&word));
        let mut unsaved = None;
        if changed {
            self.words_changed();
            unsaved = self.record(ProfileChange::RemoveWord { file, word }).err();
        }
        Ok(Changed { dictionary: entry.name, changed, unsaved })
    }

    /// The words are not the same: what was kept of checks is not used.
    fn words_changed(&mut self) {
        self.custom = None;
        self.custom_generation = self.custom_generation.wrapping_add(1);
    }

    /// A file name of its own for a dictionary called `name`: no file the person has, listed or not.
    fn free_file(&self, name: &str) -> Result<FileName, Problem> {
        let stem: String = name
            .chars()
            .map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '_' } else { c })
            .take(diacraft_prefs::MAX_STEM_CHARS - 4)
            .collect();
        let stem = stem.trim_matches(['.', ' ']);
        let stem = if FileName::new(FileKind::Dictionary, &format!("{stem}.dic")).is_ok() { stem } else { PLAIN_STEM };
        // A file is also no dictionary's name, since a command names a dictionary by either.
        let taken = |file: &str| {
            let key = file.to_lowercase();
            self.files.keys().any(|f| f.to_lowercase() == key)
                || self.options.dictionaries.iter().any(|d| d.file.to_lowercase() == key || word_key(&d.name) == word_key(file))
        };
        (1..=MOST_TRIES)
            .map(|n| if n == 1 { format!("{stem}.dic") } else { format!("{stem} {n}.dic") })
            .find(|file| !taken(file))
            .ok_or_else(|| Problem::failed("there are too many dictionary files of that name"))
            .and_then(|file| FileName::new(FileKind::Dictionary, &file).map_err(refused))
    }

    /// The name a new dictionary takes: `name` cleaned, and not one a dictionary has.
    fn free_name(&self, name: &str) -> Result<String, Problem> {
        let name: String = name.trim().chars().filter(|c| !c.is_control()).collect();
        if name.is_empty() || name.chars().count() > MAX_DICTIONARY_NAME_CHARS {
            return Err(Problem::bad(format!("`name` must be 1 to {MAX_DICTIONARY_NAME_CHARS} characters")));
        }
        let key = word_key(&name);
        if self.options.dictionaries.iter().any(|d| word_key(&d.name) == key) {
            return Err(Problem::bad(format!("there is a dictionary named `{}` already", crate::error::shown(&name))));
        }
        // A command names a dictionary by its name or its file: a name that is another's file would reach that one.
        if self.options.dictionaries.iter().any(|d| word_key(&d.file) == key) {
            return Err(Problem::bad(format!("`{}` is the file of a dictionary already: give another name", crate::error::shown(&name))));
        }
        Ok(name)
    }

    /// Adds a dictionary called `name` that serves `language`, holding `list`, and writes its file.
    pub(crate) fn add_dictionary(&mut self, name: &str, language: &str, bytes: Vec<u8>) -> Result<Changed, Problem> {
        if self.options.dictionaries.len() >= MAX_DICTIONARIES {
            return Err(Problem::failed(format!("there are {MAX_DICTIONARIES} dictionaries already")));
        }
        let name = self.free_name(name)?;
        let file = self.free_file(&name)?;
        let list = diacraft_proof::dicts::read(&bytes).map_err(refused)?;
        let entry =
            DictionaryEntry { name: name.clone(), file: file.file(), language: language.to_owned(), default: self.options.dictionaries.is_empty() };
        self.files.insert(entry.file.clone(), list);
        self.options.dictionaries.push(entry);
        self.words_changed();
        let written = self.record(ProfileChange::WriteFile { file, bytes }).err();
        let listed = self.save_list().err();
        Ok(Changed { dictionary: name, changed: true, unsaved: written.or(listed) })
    }

    /// Takes `which` off the list; its file stays.
    pub(crate) fn detach(&mut self, which: &str) -> Result<Changed, Problem> {
        let place = self.place(Some(which))?;
        let entry = self.options.dictionaries.remove(place);
        if entry.default
            && let Some(first) = self.options.dictionaries.first_mut()
        {
            first.default = true;
        }
        self.words_changed();
        let unsaved = self.save_list().err();
        Ok(Changed { dictionary: entry.name, changed: true, unsaved })
    }

    /// Makes `which` the dictionary Add writes to.
    pub(crate) fn set_default(&mut self, which: &str) -> Result<Changed, Problem> {
        let place = self.place(Some(which))?;
        let changed = !self.options.dictionaries.get(place).is_some_and(|d| d.default);
        for (at, entry) in self.options.dictionaries.iter_mut().enumerate() {
            entry.default = at == place;
        }
        let name = self.options.dictionaries.get(place).map(|d| d.name.clone()).unwrap_or_default();
        let unsaved = if changed { self.save_list().err() } else { None };
        Ok(Changed { dictionary: name, changed, unsaved })
    }

    /// Ties `which` to `language` (`all` or a tag in canonical case).
    pub(crate) fn set_dictionary_language(&mut self, which: &str, language: &str) -> Result<Changed, Problem> {
        let place = self.place(Some(which))?;
        let entry = self.options.dictionaries.get_mut(place).ok_or_else(|| Problem::failed("the dictionary went away"))?;
        let changed = entry.language != language;
        language.clone_into(&mut entry.language);
        let name = entry.name.clone();
        if changed {
            self.words_changed();
        }
        let unsaved = if changed { self.save_list().err() } else { None };
        Ok(Changed { dictionary: name, changed, unsaved })
    }

    /// Takes every word out of `which`.
    pub(crate) fn clear(&mut self, which: &str) -> Result<Changed, Problem> {
        let entry = self.entry(Some(which))?;
        let file = Self::file_of(&entry)?;
        let changed = self.files.get(&entry.file).is_some_and(|list| list.words().next().is_some());
        let mut unsaved = None;
        if changed {
            self.files.insert(entry.file.clone(), WordFile::default());
            self.words_changed();
            unsaved = self.record(ProfileChange::WriteFile { file, bytes: Vec::new() }).err();
        }
        Ok(Changed { dictionary: entry.name, changed, unsaved })
    }

    /// Ignore All: `word` is right until another drawing is made or opened. Whether it was not ignored already.
    pub(crate) fn ignore_all(&mut self, word: &str) -> Result<bool, Problem> {
        let added = self.ignored.add(word).map_err(refused)?;
        if added {
            self.ignored_generation = self.ignored_generation.wrapping_add(1);
            self.ignored_words.push(word.to_owned());
        }
        Ok(added)
    }

    /// The words Ignore All put aside, as they were given.
    pub(crate) fn ignored(&self) -> &[String] {
        &self.ignored_words
    }
}

fn refused(error: impl std::fmt::Display) -> Problem {
    Problem::failed(error.to_string())
}
