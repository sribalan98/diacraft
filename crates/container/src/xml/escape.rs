//! The XML escapes that more than one crate spells.

/// Appends `value` to `out` as the writer spells it in an attribute: `&`, `<` and `"` as references, and a line feed, a carriage return and a tab as character
/// references (a literal one would read back as a space). Nothing is checked: a character XML 1.0 does not allow is written as it is, so a writer checks first.
pub fn attribute(out: &mut Vec<u8>, value: &str) {
    for c in value.chars() {
        match c {
            '&' => out.extend_from_slice(b"&amp;"),
            '<' => out.extend_from_slice(b"&lt;"),
            '"' => out.extend_from_slice(b"&quot;"),
            '\n' => out.extend_from_slice(b"&#10;"),
            '\r' => out.extend_from_slice(b"&#13;"),
            '\t' => out.extend_from_slice(b"&#9;"),
            other => character(out, other),
        }
    }
}

/// Appends `value` to `out` as the writer spells it in text: `&`, `<` and `>` as references and a carriage return as a character reference. Nothing is checked.
pub fn text(out: &mut Vec<u8>, value: &str) {
    for c in value.chars() {
        match c {
            '&' => out.extend_from_slice(b"&amp;"),
            '<' => out.extend_from_slice(b"&lt;"),
            '>' => out.extend_from_slice(b"&gt;"),
            '\r' => out.extend_from_slice(b"&#13;"),
            other => character(out, other),
        }
    }
}

/// How many bytes the attribute spelling gives `c`: the length of what [`attribute`] appends for it.
pub fn attribute_char_len(c: char) -> usize {
    match c {
        '&' => 5,
        '<' => 4,
        '"' => 6,
        '\n' | '\r' => 5,
        '\t' => 4,
        other => other.len_utf8(),
    }
}

/// `text` for an attribute value in double quotes, with only `&`, `<`, `>` and `"` as references: line breaks and tabs stay as they are.
pub fn minimal_attribute(text: &str) -> String {
    minimal_text(text).replace('"', "&quot;")
}

/// `text` for element text, with only `&`, `<` and `>` as references.
pub fn minimal_text(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn character(out: &mut Vec<u8>, c: char) {
    let mut buf = [0u8; 4];
    out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/xml/escape/tests.rs"]
mod tests;
