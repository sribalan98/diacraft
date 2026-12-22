//! A word list read: its lines, in order.

use std::collections::HashSet;

use super::{Line, MAX_DICT_FILE_BYTES, MAX_WORDS, WordError, check_word};

/// A word list read: its lines, in order.
#[derive(Clone, Debug, Default)]
pub struct WordFile {
    lines: Vec<Line>,
    /// The lower-case form of each word, for the test of a word already there.
    pub(super) keys: HashSet<String>,
    pub(super) skipped: usize,
    /// The bytes of the list as [`WordFile::render`] writes it.
    pub(super) bytes: usize,
}

impl WordFile {
    pub(super) fn push(&mut self, line: Line) {
        self.bytes = self.bytes.saturating_add(line.text().len()).saturating_add(1);
        self.lines.push(line);
    }

    /// The words, in order.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().filter_map(|line| match line {
            Line::Word(word) => Some(word.as_str()),
            Line::Other(_) => None,
        })
    }

    /// How many lines were not a word, a comment or blank.
    pub fn skipped(&self) -> usize {
        self.skipped
    }

    /// Whether `word` is in the list, in any case.
    pub fn contains(&self, word: &str) -> bool {
        self.keys.contains(&word.trim().to_lowercase())
    }

    /// Adds `word` at the end. `Ok(false)` when it is there already, in any case. A word that is not one word, a full list and a full file refuse.
    pub fn add(&mut self, word: &str) -> Result<bool, WordError> {
        let word = check_word(word)?;
        if self.contains(word) {
            return Ok(false);
        }
        if self.keys.len() >= MAX_WORDS {
            return Err(WordError::TooMany);
        }
        if self.bytes.saturating_add(word.len()).saturating_add(1) > MAX_DICT_FILE_BYTES {
            return Err(WordError::TooBig(MAX_DICT_FILE_BYTES));
        }
        self.keys.insert(word.to_lowercase());
        self.push(Line::Word(word.to_owned()));
        Ok(true)
    }

    /// Removes `word`, in any case. Whether it was there.
    pub fn remove(&mut self, word: &str) -> bool {
        let key = word.trim().to_lowercase();
        if !self.keys.remove(&key) {
            return false;
        }
        self.lines.retain(|line| !matches!(line, Line::Word(w) if w.to_lowercase() == key));
        self.bytes = self.lines.iter().map(|line| line.text().len().saturating_add(1)).sum();
        true
    }

    /// The list as UTF-8 text, a line each, ending with a newline when there is any line.
    pub fn render(&self) -> Vec<u8> {
        let mut out = String::with_capacity(self.bytes);
        for line in &self.lines {
            out.push_str(line.text());
            out.push('\n');
        }
        out.into_bytes()
    }
}
