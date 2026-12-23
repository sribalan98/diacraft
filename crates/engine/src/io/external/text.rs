//! Pasted text (ours): decoded by its byte order mark (UTF-16) or as UTF-8, with line ends made LF, the NUL that ends a
//! Windows text and every other character a label cannot hold left out, and refused past [`MAX_TEXT_CHARS`]. Text of white space only is nothing to paste.
//! Text that is a diagram's XML is its shapes ([`super::drawio`]), read up to its own cap, and so is a scene's JSON (
//! [`super::scene`]), and so is a Mermaid flowchart ([`super::mermaid`]).

use std::sync::Arc;

use super::{Content, Read, content};
use crate::draw::MAX_TEXT_CHARS;

const UTF8_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];
const UTF16_LE: &[u8] = &[0xFF, 0xFE];
const UTF16_BE: &[u8] = &[0xFE, 0xFF];

/// The characters Windows-1252 gives the bytes 0x80 to 0x9F; the five it gives none are U+FFFD.
const HIGH: [char; 32] = [
    '\u{20AC}', '\u{FFFD}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}',
    '\u{0152}', '\u{FFFD}', '\u{017D}', '\u{FFFD}', '\u{FFFD}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{FFFD}', '\u{017E}', '\u{0178}',
];

pub(super) fn read(bytes: &[u8]) -> Result<Read, String> {
    read_as(bytes, true)
}

/// [`read`] for a person who chose the text itself: a scene and a flowchart are the words they are.
pub(super) fn read_words(bytes: &[u8]) -> Result<Read, String> {
    read_as(bytes, false)
}

fn read_as(bytes: &[u8], as_shapes: bool) -> Result<Read, String> {
    let text = decode(bytes, "text")?;
    // Diagram XML is read up to its own cap; any other text up to a label's.
    if let Some(form) = super::drawio::claim(&text)
        && let Some(read) = super::drawio::read(&text, form)?
    {
        return Ok(read);
    }
    if as_shapes && let Some(read) = super::scene::read(&text)? {
        return Ok(read);
    }
    if as_shapes && let Some(read) = super::mermaid::read(&text)? {
        return Ok(read);
    }
    if bytes.len() > super::MAX_TEXT_BYTES {
        return Err(too_long());
    }
    pasted(&text)
}

/// The words of a refusal of text longer than a shape holds.
fn too_long() -> String {
    format!("the text is more than {MAX_TEXT_CHARS} characters, the most a shape holds")
}

/// The text of `bytes`, by their byte order mark or as UTF-8.
pub(super) fn decode(bytes: &[u8], what: &str) -> Result<String, String> {
    let broken = |encoding: &str| format!("the {what} is not valid {encoding}");
    if let Some(rest) = bytes.strip_prefix(UTF16_LE) {
        return utf16(rest, u16::from_le_bytes).ok_or_else(|| broken("UTF-16"));
    }
    if let Some(rest) = bytes.strip_prefix(UTF16_BE) {
        return utf16(rest, u16::from_be_bytes).ok_or_else(|| broken("UTF-16"));
    }
    let bytes = bytes.strip_prefix(UTF8_MARK).unwrap_or(bytes);
    // A text from Windows ends with a NUL, and its block may be longer still.
    let end = bytes.iter().rposition(|b| *b != 0).map_or(0, |at| at.saturating_add(1));
    std::str::from_utf8(bytes.get(..end).unwrap_or(bytes)).map(str::to_owned).map_err(|_| broken("UTF-8"))
}

fn utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> Option<String> {
    let (pairs, rest) = bytes.as_chunks::<2>();
    // An odd byte left over is a broken text, but a NUL a block pads with.
    if rest.iter().any(|b| *b != 0) {
        return None;
    }
    let units: Vec<u16> = pairs.iter().map(|pair| unit(*pair)).collect();
    let end = units.iter().rposition(|u| *u != 0).map_or(0, |at| at.saturating_add(1));
    String::from_utf16(units.get(..end)?).ok()
}

/// The character of a byte of Windows-1252 (Western European).
pub(super) fn windows_1252(byte: u8) -> char {
    byte.checked_sub(0x80).and_then(|at| HIGH.get(usize::from(at))).copied().unwrap_or_else(|| char::from(byte))
}

/// The content a pasted `text` makes: nothing for white space alone, refused past the most characters a label holds.
pub(super) fn pasted(text: &str) -> Result<Read, String> {
    let mut out = String::with_capacity(text.len().min(MAX_TEXT_CHARS.saturating_mul(4)));
    let mut count = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let c = match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                '\n'
            }
            '\n' | '\t' => c,
            // A label holds no other control character, and no noncharacter XML cannot hold.
            c if c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}' | '\u{FEFF}') => continue,
            c => c,
        };
        count = count.saturating_add(1);
        if count > MAX_TEXT_CHARS {
            return Err(too_long());
        }
        out.push(c);
    }
    if out.trim().is_empty() {
        return Ok(Read::Nothing(None));
    }
    Ok(content(Content::Text(Arc::from(out))))
}
