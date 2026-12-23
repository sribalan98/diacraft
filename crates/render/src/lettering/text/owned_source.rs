//! The characters of a block's runs in order, with where each starts, which is what a glyph's `chars` count.

use diacraft_text::Run;

use crate::painting::target::TextSource;

/// The characters of a block's runs in order, with where each starts, which is what a glyph's `chars` count.
pub(super) struct OwnedSource {
    text: String,
    byte_at: Vec<usize>,
}

impl OwnedSource {
    pub(super) fn of(runs: &[Run]) -> OwnedSource {
        let mut text = String::new();
        let mut byte_at = Vec::new();
        for run in runs {
            for c in run.text.chars() {
                byte_at.push(text.len());
                text.push(c);
            }
        }
        byte_at.push(text.len());
        OwnedSource { text, byte_at }
    }

    pub(super) fn borrow(&self) -> TextSource<'_> {
        TextSource { text: &self.text, byte_at: &self.byte_at }
    }
}
