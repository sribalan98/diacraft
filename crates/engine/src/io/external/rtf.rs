//! The text of pasted rich text (ours): the characters of an RTF document and its line and cell breaks, with none of its formatting. The
//! RTF control words read are those that make characters (`\par`, `\line`, `\tab`, `\'hh` in Windows-1252, `\uN` with its `\ucN` fallback, the
//! quotation marks, dashes and bullet) and those that open a destination whose text is not the document's (fonts, colours, styles, information, pictures,
//! objects, headers, footers, notes, field instructions and every `\*` destination), which is left out. One pass over the bytes, at most `MAX_DEPTH`
//! groups deep; broken groups refuse the paste. **A byte above ASCII in another code page or character set** (`\ansicpg`, a font's `\fcharset`) is not
//! guessed at: the rich text then holds nothing to paste, so that the plain text beside it, which every program that copies rich text puts there too, is taken.

mod walk;

pub(super) use walk::read;

use crate::draw::MAX_TEXT_CHARS;

/// The text as it is made.
struct Out {
    text: String,
    chars: usize,
    /// A high surrogate of `\uN` waiting for its low one.
    high: Option<u16>,
    /// A byte above ASCII was in a code page this does not read.
    unreadable: bool,
}

impl Out {
    fn push(&mut self, c: char) -> Result<(), String> {
        self.chars = self.chars.saturating_add(1);
        // A CR before each LF is not counted by the text rules, and no more than twice the cap can stay within it.
        if self.chars > MAX_TEXT_CHARS.saturating_mul(2) {
            return Err(format!("the text is more than {MAX_TEXT_CHARS} characters, the most a shape holds"));
        }
        self.text.push(c);
        Ok(())
    }

    fn character(&mut self, c: char) -> Result<(), String> {
        self.high = None;
        self.push(c)
    }

    /// A UTF-16 unit of `\uN`.
    fn unit(&mut self, unit: u16) -> Result<(), String> {
        match (self.high.take(), unit) {
            (_, 0xD800..=0xDBFF) => self.high = Some(unit),
            (Some(high), 0xDC00..=0xDFFF) => {
                let c = char::decode_utf16([high, unit]).next().and_then(Result::ok).unwrap_or('\u{FFFD}');
                self.push(c)?;
            }
            (_, unit) => self.push(char::from_u32(u32::from(unit)).unwrap_or('\u{FFFD}'))?,
        }
        Ok(())
    }
}
