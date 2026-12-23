//! The ids of nodes, links, subgraphs and classes.

use diacraft_container::text::turns_text_round;

/// The characters of an id beside letters and digits. `-` and `=` are in one too, where no link starts.
const MARKS: &str = "!#$%&'*+.`?\\_/";

/// Whether `c` is a letter of another script, or one of its marks, and no space and no character that only steers how text is shown.
fn is_foreign(c: char) -> bool {
    !c.is_ascii() && !c.is_whitespace() && !c.is_control() && !turns_text_round(c) && c != '\u{feff}'
}

/// The id that `text` starts with, empty when it starts with none.
pub(crate) fn start(text: &str) -> &str {
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|(_, next)| *next);
        let is_part = match c {
            '-' => !matches!(next, Some('-' | '.' | '>')),
            '=' => next != Some('='),
            _ => c.is_ascii_alphanumeric() || MARKS.contains(c) || is_foreign(c),
        };
        if !is_part {
            return text.get(..at).unwrap_or_default();
        }
    }
    text
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/ident/tests.rs"]
mod tests;
