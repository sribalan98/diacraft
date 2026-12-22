//! How the text of a shape lies in its block.

/// How the text of a shape lies in its block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextFit {
    /// A line is wider than the block, or the lines together are taller than it.
    pub overflow: bool,
    /// A line ends inside a word.
    pub broken_word: bool,
}

impl TextFit {
    /// Whether the text stands in its block with every word whole.
    pub fn fits(self) -> bool {
        !self.overflow && !self.broken_word
    }
}
