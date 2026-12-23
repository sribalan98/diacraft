//! The lines of a label as they are put together, each without the blanks round it.

use diacraft_container::text::turns_text_round;

use crate::limits::MAX_LABEL_CHARS;

/// The lines of a label as they are put together, each without the blanks round it.
pub(super) struct Lines {
    text: String,
    /// The byte the last line starts at.
    start: usize,
    pub(super) left: usize,
    pub(super) is_cut: bool,
}

impl Lines {
    /// Adds `c`. A character that no drawing's file can hold is left out, and so is one that only turns the text after it round, which could make a label read as another.
    pub(super) fn put(&mut self, c: char) {
        let is_blank = matches!(c, ' ' | '\t');
        let is_dropped = (c.is_control() && !matches!(c, '\t' | '\n')) || turns_text_round(c) || (is_blank && self.text.len() == self.start);
        if is_dropped {
            return;
        }
        let Some(left) = self.left.checked_sub(1) else {
            self.is_cut = true;
            return;
        };
        self.left = left;
        if c == '\n' {
            self.trim();
        }
        self.text.push(c);
        if c == '\n' {
            self.start = self.text.len();
        }
    }

    /// Takes the blanks at the end of the last line away.
    pub(super) fn trim(&mut self) {
        while self.text.len() > self.start && self.text.ends_with([' ', '\t']) {
            self.text.pop();
        }
    }

    /// The text, with no empty line before or after it.
    pub(super) fn finish(mut self) -> String {
        self.trim();
        let kept = self.text.trim_matches('\n');
        if kept.len() == self.text.len() { self.text } else { kept.to_owned() }
    }
}

impl Default for Lines {
    fn default() -> Lines {
        Lines { text: String::new(), start: 0, left: MAX_LABEL_CHARS, is_cut: false }
    }
}
