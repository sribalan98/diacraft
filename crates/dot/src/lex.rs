//! The words of the language: names, strings, operators and brackets.
//!
//! The text is read as bytes, since every byte of the syntax is ASCII and the encoding of the rest is known only once the graph's `charset` is. Each byte is passed over
//! once.

mod token;

use crate::error::Refusal;
use crate::limits::MAX_ID_BYTES;
use crate::notes::{Notes, class};

pub(crate) use token::Token;

/// Most bytes of each part of a split numeral that its case keeps.
const CASE_BYTES: usize = 60;

/// How the bytes of a string are read as characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Charset {
    Utf8,
    Latin1,
}

pub(crate) struct Lexer<'a> {
    source: &'a [u8],
    at: usize,
    charset: Charset,
    pub(crate) notes: Notes,
}

impl<'a> Lexer<'a> {
    /// Reads `source` from after its byte order mark, if it has one.
    pub(crate) fn new(source: &'a [u8], charset: Charset) -> Self {
        let at = if source.starts_with(b"\xEF\xBB\xBF") { 3 } else { 0 };
        Self { source, at, charset, notes: Notes::default() }
    }

    fn rest(&self) -> &'a [u8] {
        self.source.get(self.at..).unwrap_or_default()
    }

    fn peek(&self) -> Option<u8> {
        self.source.get(self.at).copied()
    }

    /// Goes on past the bytes `wanted` takes, and gives them.
    fn while_bytes(&mut self, wanted: impl Fn(u8) -> bool) -> &'a [u8] {
        let rest = self.rest();
        let length = rest.iter().position(|byte| !wanted(*byte)).unwrap_or(rest.len());
        self.at = self.at.saturating_add(length);
        rest.get(..length).unwrap_or_default()
    }

    /// White space and comments. `#` ends a line's text wherever it stands.
    fn skip(&mut self) -> Result<(), Refusal> {
        loop {
            self.while_bytes(is_space);
            let rest = self.rest();
            if rest.starts_with(b"//") || rest.starts_with(b"#") {
                self.while_bytes(|byte| !matches!(byte, b'\n' | b'\r'));
            } else if rest.starts_with(b"/*") {
                let end = rest.get(2..).and_then(|inside| find(inside, b"*/"));
                let Some(end) = end else { return Err(Refusal::syntax(self.at, "this comment has no closing */")) };
                self.at = self.at.saturating_add(end).saturating_add(4);
            } else {
                return Ok(());
            }
        }
    }

    /// The next word, and the byte it starts at.
    pub(crate) fn next(&mut self) -> Result<(Token, usize), Refusal> {
        self.skip()?;
        let start = self.at;
        let Some(first) = self.peek() else { return Ok((Token::Eof, start)) };
        let mark = match first {
            b'{' => Token::LBrace,
            b'}' => Token::RBrace,
            b'[' => Token::LBracket,
            b']' => Token::RBracket,
            b'=' => Token::Equals,
            b':' => Token::Colon,
            b';' => Token::Semicolon,
            b',' => Token::Comma,
            b'+' => Token::Plus,
            b'"' => return Ok((self.quoted()?, start)),
            b'<' => return Ok((self.html()?, start)),
            b'-' if matches!(self.source.get(start.saturating_add(1)), Some(b'>' | b'-')) => {
                self.at = self.at.saturating_add(2);
                return Ok((Token::Edge(self.source.get(start.saturating_add(1)) == Some(&b'>')), start));
            }
            byte if is_letter(byte) => {
                let name = self.while_bytes(|byte| is_letter(byte) || byte.is_ascii_digit());
                return Ok((Token::Bare(self.decode(name, start)?), start));
            }
            b'0'..=b'9' | b'.' | b'-' => return Ok((self.numeral()?, start)),
            _ => return Err(Refusal::syntax(start, "this character cannot stand here outside quotation marks")),
        };
        self.at = self.at.saturating_add(1);
        Ok((mark, start))
    }

    /// The characters of `bytes`, the text of the name or string that starts at `start`.
    fn decode(&mut self, bytes: &[u8], start: usize) -> Result<String, Refusal> {
        if bytes.len() > MAX_ID_BYTES {
            return Err(id_too_long(start));
        }
        match self.charset {
            Charset::Latin1 => Ok(bytes.iter().copied().map(char::from).collect()),
            Charset::Utf8 => {
                let text = String::from_utf8_lossy(bytes);
                if matches!(text, std::borrow::Cow::Owned(_)) {
                    self.notes.count(class::TEXT_NOT_UTF8, 1);
                }
                Ok(text.into_owned())
            }
        }
    }

    /// A numeral: the longest match, whatever follows it. A letter right after it starts the next name, and the place is counted.
    fn numeral(&mut self) -> Result<Token, Refusal> {
        let start = self.at;
        let length = numeral_length(self.rest());
        if length == 0 {
            return Err(Refusal::syntax(start, "a number needs a digit here"));
        }
        self.at = self.at.saturating_add(length);
        let text = self.decode(self.source.get(start..self.at).unwrap_or_default(), start)?;
        if self.peek().is_some_and(is_letter) {
            let letters = self.rest().iter().take(CASE_BYTES).take_while(|byte| is_letter(**byte) || byte.is_ascii_digit()).copied();
            let case: Vec<u8> = text.bytes().take(CASE_BYTES).chain(letters).collect();
            self.notes.add(class::NUMBER_SPLIT, &String::from_utf8_lossy(&case));
        }
        Ok(Token::Bare(text))
    }

    /// A string in quotation marks. The language reads `\"` as the mark and a backslash before a line end as nothing; every other backslash stays, with the character after it, for the
    /// attribute that reads the string.
    fn quoted(&mut self) -> Result<Token, Refusal> {
        let start = self.at;
        self.at = self.at.saturating_add(1);
        let mut text = Vec::new();
        loop {
            text.extend_from_slice(self.while_bytes(|byte| !matches!(byte, b'"' | b'\\')));
            if text.len() > MAX_ID_BYTES {
                return Err(id_too_long(start));
            }
            let pair = (self.peek(), self.source.get(self.at.saturating_add(1)).copied());
            let passed = match pair {
                (Some(b'"'), _) => {
                    self.at = self.at.saturating_add(1);
                    return Ok(Token::Quoted(self.decode(&text, start)?));
                }
                (Some(_), Some(b'"')) => {
                    text.push(b'"');
                    2
                }
                (Some(_), Some(b'\n')) => 2,
                (Some(_), Some(b'\r')) if self.source.get(self.at.saturating_add(2)) == Some(&b'\n') => 3,
                (Some(_), Some(b'\r')) => 2,
                (Some(_), Some(other)) => {
                    text.extend_from_slice(&[b'\\', other]);
                    2
                }
                (_, None) | (None, _) => return Err(Refusal::syntax(start, "this string has no closing quotation mark")),
            };
            self.at = self.at.saturating_add(passed);
        }
    }

    /// An HTML string: everything up to the `>` that balances its `<`.
    fn html(&mut self) -> Result<Token, Refusal> {
        let start = self.at;
        let Some(length) = html_length(self.rest()) else { return Err(Refusal::syntax(start, "this < has no closing >")) };
        self.at = self.at.saturating_add(length);
        let inside = self.source.get(start.saturating_add(1)..self.at.saturating_sub(1)).unwrap_or_default();
        Ok(Token::Html(self.decode(inside, start)?))
    }
}

fn id_too_long(at: usize) -> Refusal {
    Refusal::too_large(at, format!("this name or string is too long: it may hold {MAX_ID_BYTES} bytes"))
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C)
}

/// A letter of a bare name: every byte past ASCII is one, so any character outside ASCII is.
fn is_letter(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte >= 0x80
}

fn find(bytes: &[u8], mark: &[u8]) -> Option<usize> {
    bytes.windows(mark.len()).position(|window| window == mark)
}

/// The length of the numeral `bytes` starts with, 0 when it starts with none: an optional `-`, then `.` and digits, or digits with an optional `.` and more digits.
pub(crate) fn numeral_length(bytes: &[u8]) -> usize {
    let sign = usize::from(bytes.first() == Some(&b'-'));
    let mut at = sign;
    let mut digits = 0_usize;
    let mut dotted = false;
    while let Some(byte) = bytes.get(at) {
        match byte {
            b'0'..=b'9' => digits = digits.saturating_add(1),
            b'.' if !dotted => dotted = true,
            _ => break,
        }
        at = at.saturating_add(1);
    }
    if digits == 0 { 0 } else { at }
}

/// The length of the HTML string `bytes` starts with, its outer `<` and `>` included, or `None` when nothing balances the `<`. A `<` or `>` inside a comment, or inside a quoted value
/// of a tag, does not count. One pass: every byte is looked at once, a comment's by the search for its end.
pub(crate) fn html_length(bytes: &[u8]) -> Option<usize> {
    let mut depth = 0_usize;
    let mut quote = None;
    let mut at = 0_usize;
    while let Some(byte) = bytes.get(at).copied() {
        if let Some(mark) = quote {
            if byte == mark {
                quote = None;
            }
        } else if byte == b'<' && depth > 0 && bytes.get(at..).is_some_and(|rest| rest.starts_with(b"<!--")) {
            let inside = at.saturating_add(4);
            let end = bytes.get(inside..).and_then(|rest| find(rest, b"-->"))?;
            at = inside.saturating_add(end).saturating_add(3);
            continue;
        } else if byte == b'<' {
            depth = depth.saturating_add(1);
        } else if byte == b'>' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(at.saturating_add(1));
            }
        } else if depth > 1 && matches!(byte, b'"' | b'\'') {
            quote = Some(byte);
        }
        at = at.saturating_add(1);
    }
    None
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/lex/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/dot/src/lex/kani_proofs.rs"]
mod kani_proofs;
