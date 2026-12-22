//! A place in the text of a file: a line and a column, both counted from 1.

use diacraft_container::xml::{XmlText, offset_in_text};

/// A place in the text of a file: a line and a column, both counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub line: usize,
    pub column: usize,
}

impl Place {
    /// The place `offset` bytes into the text of `bytes`. The parser counts the bytes of a byte order mark, which is no part of the text.
    pub(crate) fn of(bytes: &[u8], offset: usize) -> Place {
        let offset = offset_in_text(bytes, offset);
        match XmlText::new(bytes) {
            Ok(text) => Place::in_text(text.as_str().as_bytes(), offset),
            // Bytes that are not text in their encoding are counted as they are, after the mark.
            Err(_) => Place::in_text(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes), offset),
        }
    }

    fn in_text(text: &[u8], offset: usize) -> Place {
        let before = text.get(..offset.min(text.len())).unwrap_or_default();
        let line_start = before.iter().rposition(|b| *b == b'\n').map_or(0, |at| at.saturating_add(1));
        let line = before.iter().filter(|b| **b == b'\n').count().saturating_add(1);
        // A column is a character: the bytes that continue one are not counted.
        let column = before.get(line_start..).unwrap_or_default().iter().filter(|b| (**b & 0xC0) != 0x80).count().saturating_add(1);
        Place { line, column }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vdx/src/error/place/tests.rs"]
mod tests;
