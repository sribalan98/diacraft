//! What is being built.

use super::Paragraph;
use diacraft_doc::lang::Effective;
use diacraft_proof::{FIELD_SEPARATOR, Span};

/// What is being built.
#[derive(Default)]
pub(super) struct Builder {
    pub(super) paragraphs: Vec<Paragraph>,
    text: String,
    spans: Vec<Span>,
    pub(super) fields: Vec<usize>,
    /// Characters of `text` so far.
    pub(super) chars: usize,
    /// The editable character the open paragraph starts at, and the next editable one.
    pub(super) start: usize,
    pub(super) editable: usize,
    pub(super) bytes: u64,
}

impl Builder {
    fn put(&mut self, c: char, language: &Effective) {
        self.text.push(c);
        let at = self.chars;
        self.chars = self.chars.saturating_add(1);
        match self.spans.last_mut() {
            Some(span) if span.range.end == at && span.language == *language => span.range.end = self.chars,
            _ => self.spans.push(Span { range: at..self.chars, language: language.clone() }),
        }
    }

    /// A character of the shape's own text: a line end closes the paragraph.
    pub(super) fn character(&mut self, c: char, language: &Effective) {
        if c == '\n' {
            self.editable = self.editable.saturating_add(1);
            self.close();
        } else {
            self.put(c, language);
            self.editable = self.editable.saturating_add(1);
        }
    }

    /// A field: a separator that is no character of the shape's editable text.
    pub(super) fn field(&mut self, language: &Effective) {
        self.fields.push(self.chars);
        self.put(FIELD_SEPARATOR, language);
    }

    pub(super) fn close(&mut self) {
        if !self.text.is_empty() {
            self.bytes = self.bytes.saturating_add(self.text.len() as u64);
            self.paragraphs.push(Paragraph {
                text: std::mem::take(&mut self.text),
                spans: std::mem::take(&mut self.spans),
                start: self.start,
                fields: std::mem::take(&mut self.fields),
            });
        }
        self.text.clear();
        self.spans.clear();
        self.fields.clear();
        self.chars = 0;
        self.start = self.editable;
    }
}
