//! The builder of a shape's text.

use diacraft_doc::TextPart;

/// The line break of the model's text.
const LINE_BREAK: char = '\u{2028}';

/// A text being put together.
pub(super) struct Made {
    pub(super) parts: Vec<TextPart>,
    /// The characters since the last marker.
    pub(super) run: String,
    /// The characters so far, and the most.
    pub(super) characters: usize,
    pub(super) most: usize,
    /// A paragraph starts here: at the start of the text and after each paragraph's end.
    pub(super) at_start: bool,
    pub(super) cut: bool,
}

impl Made {
    /// Adds characters, as many as the limit leaves.
    pub(super) fn add(&mut self, text: &str) {
        for c in text.chars() {
            if self.characters >= self.most {
                self.cut = true;
                return;
            }
            self.characters = self.characters.saturating_add(1);
            self.at_start = c == '\n';
            // A carriage return survives the parser only where the file wrote it as a reference: a line break.
            self.run.push(if c == '\r' { LINE_BREAK } else { c });
        }
    }
}
