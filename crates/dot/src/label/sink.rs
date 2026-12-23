//! The text of a label as it is built: paragraphs of characters, cut at the most a label shows.

use diacraft_container::entity::{WINDOW, decode_reference};
use diacraft_container::text::turns_text_round;

use super::{Align, Paragraph};
use crate::limits::MAX_LABEL_CHARS;

pub(super) struct Sink {
    done: Vec<Paragraph>,
    text: String,
    /// What may be a character reference: an `&` and what came after it, until a `;` or too much.
    reference: String,
    /// How many more characters fit. The end of a paragraph counts as one.
    left: usize,
    cut: bool,
}

impl Sink {
    /// Whether the label is full, so that nothing more is worth reading.
    pub(super) fn is_cut(&self) -> bool {
        self.cut
    }

    fn fits(&mut self) -> bool {
        match self.left.checked_sub(1) {
            Some(left) => self.left = left,
            None => self.cut = true,
        }
        !self.cut
    }

    /// Adds a character that is no part of a reference. One that a drawing's file cannot hold is left out, and so is one that turns text round.
    fn put(&mut self, c: char) {
        let kept = c == '\t' || !(c.is_control() || turns_text_round(c));
        if kept && self.fits() {
            self.text.push(c);
        }
    }

    /// Ends what might have been a reference and is none: its characters are text.
    fn settle(&mut self) {
        for c in std::mem::take(&mut self.reference).chars() {
            self.put(c);
        }
    }

    pub(super) fn push(&mut self, c: char) {
        if c == '&' {
            self.settle();
            self.reference.push(c);
        } else if self.reference.is_empty() {
            self.put(c);
        } else if c == ';' {
            let found = self.reference.get(1..).and_then(decode_reference);
            match found {
                Some(named) => {
                    self.reference.clear();
                    self.put(named);
                }
                None => {
                    self.settle();
                    self.put(c);
                }
            }
        } else {
            self.reference.push(c);
            if self.reference.len() > WINDOW {
                self.settle();
            }
        }
    }

    /// Adds `text` as far as it fits.
    pub(super) fn push_str(&mut self, text: &str) {
        for c in text.chars() {
            if self.cut {
                return;
            }
            self.push(c);
        }
    }

    /// Ends the paragraph, an empty one too.
    pub(super) fn end(&mut self, align: Align) {
        self.settle();
        if self.fits() {
            self.done.push(Paragraph { align, text: std::mem::take(&mut self.text) });
        }
    }

    /// Ends a block of text, a field or a cell: what is left of its text is a centred paragraph, and nothing left is none.
    pub(super) fn end_block(&mut self) {
        self.settle();
        if !self.text.is_empty() {
            // The end of the last paragraph is no character of the label.
            self.done.push(Paragraph { align: Align::Centre, text: std::mem::take(&mut self.text) });
        }
    }

    /// [`Sink::end_block`] where spaces alone are no text: between the cells of a table.
    pub(super) fn end_cell(&mut self) {
        self.settle();
        if self.text.trim().is_empty() {
            self.text.clear();
        }
        self.end_block();
    }

    /// The paragraphs, and whether the text was cut.
    pub(super) fn finish(mut self) -> (Vec<Paragraph>, bool) {
        self.end_block();
        (self.done, self.cut)
    }
}

impl Default for Sink {
    fn default() -> Self {
        Self { done: Vec::new(), text: String::new(), reference: String::new(), left: MAX_LABEL_CHARS, cut: false }
    }
}
