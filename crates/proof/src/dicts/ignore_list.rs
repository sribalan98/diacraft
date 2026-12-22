//! The words Ignore All put aside for the open drawing.

use std::collections::HashSet;

use super::{DictError, MAX_DICT_WORDS, check_word, word_key};

/// The words Ignore All put aside for the open drawing. It is not saved, and another drawing starts with an empty one.
#[derive(Debug, Default)]
pub struct IgnoreList {
    keys: HashSet<String>,
}

impl IgnoreList {
    /// Adds `word`. `Ok(false)` when it is there already, in any case.
    ///
    /// # Errors
    ///
    /// [`DictError`] when `word` is not one word, or the list is full.
    pub fn add(&mut self, word: &str) -> Result<bool, DictError> {
        let key = word_key(check_word(word)?);
        if self.keys.contains(&key) {
            return Ok(false);
        }
        if self.keys.len() >= MAX_DICT_WORDS {
            return Err(DictError::TooMany);
        }
        self.keys.insert(key);
        Ok(true)
    }

    /// Whether `word` is ignored.
    pub fn contains(&self, word: &str) -> bool {
        !self.keys.is_empty() && self.keys.contains(&word_key(word))
    }

    /// The count of words.
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Whether no word is ignored.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Forgets every word, for another drawing.
    pub fn clear(&mut self) {
        self.keys.clear();
    }
}
