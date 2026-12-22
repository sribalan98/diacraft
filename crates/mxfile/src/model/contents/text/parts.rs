//! The text's parts as they are made: characters are kept in a buffer that a marker or a field closes, so that the line feed that ends a paragraph is in the characters before it.

use std::sync::Arc;

use diacraft_doc::TextPart;

/// The text's parts as they are made: characters are kept in a buffer that a marker or a field closes, so that the line feed that ends a paragraph is in the characters before it.
#[derive(Default)]
pub(super) struct Parts {
    list: Vec<TextPart>,
    buf: String,
}

impl Parts {
    pub(super) fn chars(&mut self, s: &str) {
        self.buf.push_str(s);
    }

    fn flush(&mut self) {
        if !self.buf.is_empty() {
            let text = std::mem::take(&mut self.buf);
            self.list.push(TextPart::Chars(Arc::from(text.as_str())));
        }
    }

    pub(super) fn marker(&mut self, part: TextPart) {
        self.flush();
        self.list.push(part);
    }

    pub(super) fn field(&mut self, ix: u32, shown: &str) {
        self.flush();
        self.list.push(TextPart::Fld { ix, text: Arc::from(shown) });
    }

    pub(super) fn finish(mut self) -> Vec<TextPart> {
        self.flush();
        self.list
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/contents/text/parts/tests.rs"]
mod tests;
