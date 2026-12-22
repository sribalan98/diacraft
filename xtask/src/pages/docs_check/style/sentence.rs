//! Counts the words and the sentences of a cleaned piece of text.

use super::inline::{self, Piece};

/// A character a reader does not see, put for the dot of an abbreviation and for a code span that holds no text. No sentence
/// ends at it, and it is part of no word or code name.
const HIDDEN: char = '\u{1}';

/// An abbreviation whose dots end no sentence, and what must follow it for that to hold.
const ABBREVIATIONS: &[(&str, bool, Follows)] = &[
    ("e.g.", false, Follows::Anything),
    ("i.e.", false, Follows::Anything),
    ("etc.", false, Follows::Word),
    ("vs.", false, Follows::Anything),
    ("cf.", false, Follows::Anything),
    ("No.", false, Follows::Digit),
    ("incl.", false, Follows::Anything),
    ("approx.", false, Follows::Anything),
    ("Fig.", false, Follows::Anything),
    ("Mr.", true, Follows::Anything),
    ("Dr.", true, Follows::Anything),
    ("St.", true, Follows::Anything),
];

#[derive(Debug, Clone, Copy)]
enum Follows {
    Anything,
    /// Spaces and then a letter or `(`.
    Word,
    /// Perhaps spaces, then a digit.
    Digit,
}

/// Where a character of a text stands to its code spans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Code {
    Outside,
    /// The first character of a code span that is no space.
    Opens,
    /// Any other character of a code span.
    Inside,
}

/// The words: the runs between spaces that hold a letter or a digit.
pub fn words(text: &str) -> usize {
    text.split_whitespace().filter(|w| w.chars().any(|c| c.is_ascii_alphanumeric())).count()
}

/// The number of words of each sentence of `text`, whose code spans keep their backticks. A sentence ends at `.`, `!` or `?`
/// before a capital, a digit, a code name or a code span.
pub fn lengths(text: &str) -> Vec<usize> {
    let (mut chars, code) = read_code(text);
    hide_abbreviation_dots(&mut chars);
    let mut out = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while at < chars.len() {
        if let Some(next) = boundary(&chars, &code, at) {
            push_words(&mut out, &chars, start, at + 1);
            start = next;
            at = next;
        } else {
            at += 1;
        }
    }
    push_words(&mut out, &chars, start, chars.len());
    out
}

fn push_words(out: &mut Vec<usize>, chars: &[char], start: usize, end: usize) {
    let text: String = chars.get(start..end).unwrap_or_default().iter().collect();
    let count = words(&text);
    if count > 0 {
        out.push(count);
    }
}

/// The characters of `text` without its backticks, and where each stands to the code spans.
fn read_code(text: &str) -> (Vec<char>, Vec<Code>) {
    let mut chars = Vec::with_capacity(text.len());
    let mut code = Vec::with_capacity(text.len());
    for piece in inline::pieces(text) {
        let (part, span) = match piece {
            Piece::Text(part) => (part, false),
            Piece::Span { body, .. } => (body, true),
        };
        let mut opened = false;
        for c in part.chars().filter(|&c| c != '`') {
            let opens = span && !opened && !c.is_whitespace();
            opened |= opens;
            chars.push(c);
            code.push(if opens {
                Code::Opens
            } else if span {
                Code::Inside
            } else {
                Code::Outside
            });
        }
        // A span loses a tag it holds, and still starts where it stands.
        if span && !opened {
            chars.push(HIDDEN);
            code.push(Code::Opens);
        }
    }
    (chars, code)
}

/// Where the next sentence starts, when the character at `at` ends one.
fn boundary(chars: &[char], code: &[Code], at: usize) -> Option<usize> {
    if !matches!(chars.get(at), Some('.' | '!' | '?')) || code.get(at) != Some(&Code::Outside) {
        return None;
    }
    let mut closed = at + 1;
    while matches!(chars.get(closed), Some('"' | '\'' | ')' | ']' | '*' | '_')) {
        closed += 1;
    }
    let spaced = skip_spaces(chars, closed);
    // A code span starts a sentence whatever it holds, after a full stop that is not in a code span itself.
    let span = code.get(at) == Some(&Code::Outside) && code.get(spaced) == Some(&Code::Opens);
    if spaced > closed && chars.get(spaced).is_some_and(|&c| span || !(c.is_ascii_lowercase() || matches!(c, ',' | ';' | ':' | ')' | HIDDEN))) {
        return Some(spaced);
    }
    // A sentence may start with a lower-case code name (`file.open`, `diacraft-cli`, `--flag`), right after its full stop.
    let next = skip_spaces(chars, at + 1);
    (next > at + 1 && starts_code_name(chars, next)).then_some(next)
}

fn skip_spaces(chars: &[char], mut at: usize) -> usize {
    while chars.get(at).is_some_and(|c| c.is_whitespace()) {
        at += 1;
    }
    at
}

fn starts_code_name(chars: &[char], at: usize) -> bool {
    let tail: String = chars.get(at..).unwrap_or_default().iter().take(12).collect();
    if tail.starts_with("diacraft-cli") || (tail.starts_with("diacraft") && !chars.get(at + 8).is_some_and(|&c| is_word(c))) {
        return true;
    }
    if tail.starts_with("--") {
        return chars.get(at + 2).is_some_and(char::is_ascii_lowercase);
    }
    if !chars.get(at).is_some_and(char::is_ascii_lowercase) {
        return false;
    }
    // A lower-case word joined to another by `.` or `_`.
    let mut end = at + 1;
    while let Some(&c) = chars.get(end) {
        let joins = chars.get(end + 1).is_some_and(|&n| is_word(n) || n == '-');
        if (c == '.' || c == '_') && joins {
            return true;
        }
        if !(is_word(c) || c == '-') {
            break;
        }
        end += 1;
    }
    false
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Puts [`HIDDEN`] for the dots of abbreviations, so that they end nothing and no character moves.
fn hide_abbreviation_dots(chars: &mut [char]) {
    let mut at = 0;
    while at < chars.len() {
        let starts_word = at == 0 || !chars.get(at - 1).is_some_and(|&c| is_word(c));
        match starts_word.then(|| abbreviation_at(chars, at)).flatten() {
            Some(length) => {
                for c in chars.get_mut(at..at + length).unwrap_or_default().iter_mut().filter(|c| **c == '.') {
                    *c = HIDDEN;
                }
                at += length;
            }
            None => at += 1,
        }
    }
}

/// The length of the abbreviation that starts at `at`.
fn abbreviation_at(chars: &[char], at: usize) -> Option<usize> {
    ABBREVIATIONS.iter().find_map(|&(name, exact_case, follows)| {
        let length = name.len();
        let found = chars.get(at..at + length)?;
        let same = name.chars().zip(found).all(|(a, &b)| if exact_case { a == b } else { a.eq_ignore_ascii_case(&b) });
        let after = skip_spaces(chars, at + length);
        let follows_ok = match follows {
            Follows::Anything => true,
            Follows::Word => after > at + length && chars.get(after).is_some_and(|&c| c.is_ascii_alphabetic() || c == '('),
            Follows::Digit => chars.get(after).is_some_and(char::is_ascii_digit),
        };
        (same && follows_ok).then_some(length)
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/xtask/src/pages/docs_check/style/sentence/tests.rs"]
mod tests;
