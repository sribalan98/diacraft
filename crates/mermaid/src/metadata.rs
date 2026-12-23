//! The body of `id@{ key: value, ... }`, read as a flat list of pairs.

use std::borrow::Cow;

use crate::cursor::{Cursor, is_blank};
use crate::error::Refusal;
use crate::limits::MAX_LIST_BYTES;

/// A key and its value, without their quotes.
pub(crate) type Pair<'a> = (&'a str, Cow<'a, str>);

/// Reads the body at `cursor`, which is past the `{`, and takes its `}`.
pub(crate) fn read<'a>(cursor: &mut Cursor<'a>) -> Result<Vec<Pair<'a>>, Refusal> {
    let opened = cursor.at;
    let mut pairs = Vec::new();
    loop {
        cursor.take_while(|c| is_blank(c) || matches!(c, '\n' | ','));
        if cursor.eat("}") {
            return Ok(pairs);
        }
        if cursor.is_done() {
            return Err(Refusal::syntax(opened, "the braces after @ are not closed"));
        }
        let key = cursor.take_while(|c| !matches!(c, ':' | ',' | '}' | '\n')).trim().trim_matches(['"', '\'']);
        if key.is_empty() || !cursor.eat(":") {
            return Err(Refusal::syntax(cursor.at, "a key, a colon and a value are expected in the braces after @"));
        }
        cursor.skip_blanks();
        pairs.push((key, value(cursor)?));
        if cursor.at.saturating_sub(opened) > MAX_LIST_BYTES {
            return Err(Refusal::too_large(opened, format!("the braces after an @ hold more than {MAX_LIST_BYTES} bytes")));
        }
    }
}

fn value<'a>(cursor: &mut Cursor<'a>) -> Result<Cow<'a, str>, Refusal> {
    match cursor.peek() {
        Some(quote @ ('"' | '\'')) => quoted(cursor, quote),
        Some('[' | '{' | '&' | '*' | '!' | '|' | '>') => Err(Refusal::syntax(
            cursor.at,
            "a value in the braces after @ is a word, a number or a text in quotes: lists, maps and other YAML are not read",
        )),
        _ => Ok(Cow::Borrowed(cursor.take_while(|c| !matches!(c, ',' | '}' | '\n')).trim_end())),
    }
}

/// A text in quotes. Two single quotes are one, and a backslash before a double quote, a backslash or an `n` is how YAML writes it, or a line end.
fn quoted<'a>(cursor: &mut Cursor<'a>, quote: char) -> Result<Cow<'a, str>, Refusal> {
    let opened = cursor.at;
    cursor.take(1);
    let start = cursor.at;
    let mut text = String::new();
    let mut is_changed = false;
    loop {
        let part = cursor.take_while(|c| c != quote && (c != '\\' || quote == '\''));
        text.push_str(part);
        let rest = cursor.rest();
        let (written, meant) = if quote == '\'' && rest.starts_with("''") {
            (2, "'")
        } else if cursor.peek() == Some(quote) {
            let whole = cursor.between(start, cursor.at);
            cursor.take(1);
            return Ok(if is_changed { Cow::Owned(text) } else { Cow::Borrowed(whole) });
        } else if rest.starts_with("\\\"") {
            (2, "\"")
        } else if rest.starts_with("\\\\") {
            (2, "\\")
        } else if rest.starts_with("\\n") {
            (2, "\n")
        } else if rest.starts_with('\\') {
            (1, "\\")
        } else {
            return Err(Refusal::syntax(opened, "a quote is not closed"));
        };
        cursor.take(written);
        text.push_str(meant);
        is_changed = true;
        if cursor.at.saturating_sub(opened) > MAX_LIST_BYTES {
            return Err(Refusal::too_large(opened, format!("the braces after an @ hold more than {MAX_LIST_BYTES} bytes")));
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/metadata/tests.rs"]
mod tests;
