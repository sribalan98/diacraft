//! A line of a word list.

/// A line of a word list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Line {
    Word(String),
    /// A comment, a blank line, or a line that is not a word, as it was.
    Other(String),
}

impl Line {
    pub(super) fn text(&self) -> &str {
        let (Line::Word(text) | Line::Other(text)) = self;
        text
    }
}
