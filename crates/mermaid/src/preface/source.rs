//! The text the parser reads: the header's line and what follows it, with one LF for each line end.

use super::Preface;
use crate::error::{Error, Refusal};
use crate::notes::{Notes, class};

/// The text the parser reads: the header's line and what follows it, with one LF for each line end.
pub(crate) struct Source<'a> {
    pub(crate) text: String,
    /// The number in the given text of each line of `text`.
    lines: Vec<u32>,
    preface: Preface<'a>,
}

impl<'a> Source<'a> {
    pub(crate) fn of(text: &'a str) -> Result<Source<'a>, Error> {
        let mut preface = Preface::new(text);
        let mut source = String::with_capacity(text.len().saturating_add(1));
        let mut lines = Vec::new();
        while let Some((line, number)) = preface.next_line()? {
            if lines.is_empty() && line.trim().is_empty() {
                continue;
            }
            source.push_str(line);
            source.push('\n');
            lines.push(number);
        }
        Ok(Source { text: source, lines, preface })
    }

    /// The line that should be the header.
    pub(crate) fn first_line(&self) -> &str {
        self.text.split('\n').next().unwrap_or_default()
    }

    /// `refusal` with its line in the given text.
    pub(crate) fn placed(&self, refusal: Refusal) -> Error {
        let before = self.text.as_bytes().get(..refusal.at).unwrap_or(self.text.as_bytes());
        let at = before.iter().filter(|byte| **byte == b'\n').count();
        refusal.placed_at(self.lines.get(at).or(self.lines.last()).copied().unwrap_or(1))
    }

    /// Counts what was taken away: a key of the front matter and a directive each once.
    pub(crate) fn count(&self, notes: &mut Notes) {
        self.preface.keys.iter().for_each(|key| notes.add(class::CONFIG_IGNORED, key));
        self.preface.directives.iter().for_each(|word| notes.add(class::DIRECTIVE_IGNORED, word));
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/preface/source/tests.rs"]
mod tests;
