//! What a reader tells about the text of a file: the characters a label leaves out because they could make it read as another (the embeddings, overrides and isolates
//! that turn text round, and the noncharacters U+FFFE and U+FFFF that no drawing's file can hold), and the line a byte is on.

/// Whether `c` turns the text after it round (U+202A to U+202E, U+2066 to U+2069) or is one of the noncharacters U+FFFE and U+FFFF.
pub fn turns_text_round(c: char) -> bool {
    matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{fffe}' | '\u{ffff}')
}

/// The line byte `at` of `text` is on, from 1: a line ends at LF, at CR LF or at a CR alone. An offset past the end counts as the end.
pub fn line_of(text: &[u8], at: usize) -> usize {
    let before = text.get(..at.min(text.len())).unwrap_or(text);
    let mut line = 1_usize;
    let mut bytes = before.iter().peekable();
    while let Some(byte) = bytes.next() {
        match byte {
            b'\r' => {
                bytes.next_if_eq(&&b'\n');
                line = line.saturating_add(1);
            }
            b'\n' => line = line.saturating_add(1),
            _ => {}
        }
    }
    line
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/container/src/text/tests.rs"]
mod tests;
