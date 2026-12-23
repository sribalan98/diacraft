//! Escapes: how a string the XML cannot hold as it is, or the attribute cap would refuse, is written and read back exactly.
//!
//! **Strings.** A character XML 1.0 forbids (a control character other than tab, line feed and carriage return, U+FFFE and U+FFFF) is written
//! in base64: the string's UTF-8 bytes in the standard alphabet with padding. The XML reader caps an attribute by the bytes as written, and the
//! writer spells `"` as `&quot;` (six bytes) and a line feed as `&#10;` (five), so a value is held to [`ATTR_MAX_BYTES`] as an attribute, and a
//! longer one goes in the text of an element (which has no cap but the part's).
//!
//! **Numbers** need no escape: an integer is its decimal text, a cell's value is the text the file holds, and the format has no floating-point
//! number (`docs/diacraft-format.md` 3.1).

use diacraft_container::base64::sextet;
use diacraft_container::xml::{escape::attribute_char_len, first_bad_char};

/// The longest text held as an attribute, in bytes: sixteen times the 1 MiB cap of the XML reader leaves to the escapes the writer spells a byte
/// with (at most six bytes), and a base64 text (four thirds). A longer text is written in an element.
pub const ATTR_MAX_BYTES: usize = 16 * 1024;

/// The most bytes an attribute value may have **as written**: the XML reader's cap ([`diacraft_container::limits::MAX_XML_ATTR_BYTES`]), which it holds
/// the value to as the bytes of the file, escapes and all.
pub(crate) const ATTR_WRITTEN_MAX: usize = diacraft_container::limits::MAX_XML_ATTR_BYTES;

/// How many bytes `value` is as the container's writer spells it in an attribute: `&` is `&amp;` (5), `<` is `&lt;` (4), `"` is `&quot;` (6), a line feed and
/// a carriage return are `&#10;` and `&#13;` (5 each), a tab is `&#9;` (4), and any other character is its UTF-8 bytes. It saturates, and stops counting once
/// it is past the cap, so that a value of any size is measured in at most the cap's worth of characters.
pub(crate) fn attr_written_len(value: &str) -> usize {
    let mut total = 0usize;
    for c in value.chars() {
        total = total.saturating_add(attribute_char_len(c));
        if total > ATTR_WRITTEN_MAX {
            break;
        }
    }
    total
}

/// [`attr_written_len`] without its stop at the reader's cap: the whole length, for the total of a part.
pub(crate) fn attr_written_total(value: &str) -> u64 {
    value.chars().map(|c| attribute_char_len(c) as u64).sum()
}

/// Whether the container's writer can write a processing instruction of this target and data **as a node of the XML**. A tree made by other means than a read
/// can hold one it refuses: a target that is no XML name (`<??>`, `<?1a d?>`), or `xml` in any case. The reader refuses both in a file.
pub(crate) fn pi_writable(target: &str, data: &str) -> bool {
    diacraft_container::xml::is_name(target) && !target.eq_ignore_ascii_case("xml") && !data.contains("?>") && first_bad_char(data).is_none()
}

/// Whether the container's writer can write a comment of this text as a node: no `--`, no dash at the end, no character XML forbids.
pub(crate) fn comment_writable(text: &str) -> bool {
    !text.contains("--") && !text.ends_with('-') && first_bad_char(text).is_none()
}

/// Whether `text` has a character the XML reader refuses, so that it is written in base64.
pub fn needs_base64(text: &str) -> bool {
    first_bad_char(text).is_some()
}

/// The bytes of base64 `text`: the standard alphabet, padded, with nothing else in it (no white space, no padding but at the end) and the unused
/// bits of the last symbol zero, so that what is read is what the writer writes. `None` for anything else.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let (groups, rest) = text.as_bytes().as_chunks::<4>();
    if !rest.is_empty() {
        return None;
    }
    let count = groups.len();
    let mut out: Vec<u8> = Vec::new();
    out.try_reserve(count.saturating_mul(3)).ok()?;
    for (at, group) in groups.iter().enumerate() {
        let [a, b, c, d] = *group;
        let last = at + 1 == count;
        let (a, b) = (sextet(a).map(u32::from)?, sextet(b).map(u32::from)?);
        match (c, d) {
            (b'=', b'=') if last => {
                if b & 0xF != 0 {
                    return None;
                }
                out.push(u8::try_from(((a << 2) | (b >> 4)) & 0xFF).ok()?);
            }
            (c, b'=') if last => {
                let c = sextet(c).map(u32::from)?;
                if c & 0x3 != 0 {
                    return None;
                }
                let n = (a << 10) | (b << 4) | (c >> 2);
                out.push(u8::try_from((n >> 8) & 0xFF).ok()?);
                out.push(u8::try_from(n & 0xFF).ok()?);
            }
            (c, d) => {
                let n = (a << 18) | (b << 12) | (sextet(c).map(u32::from)? << 6) | sextet(d).map(u32::from)?;
                out.push(u8::try_from((n >> 16) & 0xFF).ok()?);
                out.push(u8::try_from((n >> 8) & 0xFF).ok()?);
                out.push(u8::try_from(n & 0xFF).ok()?);
            }
        }
    }
    Some(out)
}

/// The string `text` holds when it is base64 of UTF-8, else `None`.
pub fn base64_string(text: &str) -> Option<String> {
    String::from_utf8(base64_decode(text)?).ok()
}

/// 1 or 0 (`true` and `false` are read); any other text is no setting.
pub fn setting(text: &str) -> Option<bool> {
    match text {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/escape/tests.rs"]
mod tests;
