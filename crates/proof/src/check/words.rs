//! The custom dictionaries that are read and the drawing's Ignore All list.

use diacraft_doc::lang::Tag;

use super::Options;
use crate::dicts::{CustomDictionaries, IgnoreList};

/// The custom dictionaries that are read and the drawing's Ignore All list.
#[derive(Clone, Copy, Debug)]
pub struct Words<'a> {
    pub custom: &'a CustomDictionaries,
    pub ignored: &'a IgnoreList,
}

impl Words<'_> {
    /// Whether the person's words take `word`, in a run of `language`.
    pub(super) fn take(&self, word: &str, language: Option<&Tag>, options: &Options) -> bool {
        self.ignored.contains(word) || (!options.main_dictionary_only && language.is_some_and(|l| self.custom.contains(word, l)))
    }
}
