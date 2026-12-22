//! The letters a layout draws, as text: for a writer that says a shape's text in characters and not in glyphs.

use std::ops::Range;

use crate::model::Run;
use crate::prepare::letters_of;

/// The text of some runs as a layout draws it: in capitals where `Case` says so, with a line feed for each break of its own (a paragraph's end, or a line's within one), and without the
/// characters that draw nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShownText {
    text: String,
    /// Where each character of the runs starts in `text`, and the end.
    starts: Vec<usize>,
}

impl ShownText {
    /// The text of `runs`, as far as a layout reads them.
    #[must_use]
    pub fn new(runs: &[Run]) -> ShownText {
        let (mut text, mut starts) = (String::new(), vec![0]);
        letters_of(runs, |letters| {
            text.extend(letters);
            starts.push(text.len());
        });
        ShownText { text, starts }
    }

    /// What the characters `chars` of the runs draw, counted as [`crate::Line::chars`] counts them.
    #[must_use]
    pub fn of(&self, chars: Range<usize>) -> &str {
        let at = |n: usize| self.starts.get(n).copied().unwrap_or(self.text.len());
        self.text.get(at(chars.start)..at(chars.end)).unwrap_or("")
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/text/src/shown/tests.rs"]
mod tests;
