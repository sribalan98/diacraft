//! The tokens of Rust source that the text scans read: comments, literals, delimiters and `#[cfg(test)]`.
//!
//! One walk of the bytes that knows a comment from a string from a char literal from a lifetime. Names, numbers, operators and
//! blank space give no token. Which item a `#[cfg(test)]` covers is the reader's own rule: the brands scan and the export strip
//! end it at different places. A text that does not compile is still read to its end: an open comment or string ends there.

mod spans;

pub use spans::{RustSpans, rust_spans};

/// The attribute of a test item, as it is written.
const CFG_TEST: &[u8] = b"#[cfg(test)]";

/// The walk over one text: its bytes and where the walk stands in them.
pub(crate) struct Lexer<'a> {
    text: &'a [u8],
    at: usize,
}

/// One token: what it is, and the bytes it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

/// What a token is, and so which bytes it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenKind {
    /// A line comment without its line end, or a block comment with the comments nested in it.
    Comment,
    /// The body of a string literal, between its quotes, its escapes as written.
    Str {
        raw: bool,
    },
    /// A char literal, its quotes included.
    Char,
    /// `#[cfg(test)]`.
    CfgTest,
    /// `{`, `(` or `[`.
    Open(u8),
    /// `}`, `)` or `]`.
    Close(u8),
    Comma,
    Semicolon,
}

impl<'a> Lexer<'a> {
    pub(crate) fn new(text: &'a [u8]) -> Lexer<'a> {
        Lexer { text, at: 0 }
    }

    /// The byte at `at`, or 0 past the end.
    fn byte(&self, at: usize) -> u8 {
        self.text.get(at).copied().unwrap_or(0)
    }

    /// The token `start..end`; the walk goes on at `next`.
    fn token(&mut self, kind: TokenKind, start: usize, end: usize, next: usize) -> Token {
        self.at = next;
        Token { kind, start, end }
    }

    fn cfg_test(&mut self) -> Option<Token> {
        let start = self.at;
        let end = start + CFG_TEST.len();
        (self.text.get(start..end) == Some(CFG_TEST)).then(|| self.token(TokenKind::CfgTest, start, end, end))
    }

    /// The comment that a slash begins, if it begins one.
    fn comment(&mut self) -> Option<Token> {
        match self.byte(self.at + 1) {
            b'/' => Some(self.line_comment()),
            b'*' => Some(self.block_comment()),
            _ => None,
        }
    }

    fn line_comment(&mut self) -> Token {
        let start = self.at;
        let end = self.text.get(start..).and_then(|rest| rest.iter().position(|&b| b == b'\n')).map_or(self.text.len(), |p| start + p);
        self.token(TokenKind::Comment, start, end, end)
    }

    fn block_comment(&mut self) -> Token {
        let start = self.at;
        let (mut nest, mut end) = (0usize, start);
        while end < self.text.len() {
            if self.byte(end) == b'/' && self.byte(end + 1) == b'*' {
                nest += 1;
                end += 2;
            } else if self.byte(end) == b'*' && self.byte(end + 1) == b'/' {
                nest = nest.saturating_sub(1);
                end += 2;
                if nest == 0 {
                    break;
                }
            } else {
                end += 1;
            }
        }
        self.token(TokenKind::Comment, start, end, end)
    }

    /// `r"…"`, `r#"…"#`, `br"…"` or `cr"…"`: none when these letters belong to a name. A `b"…"` or `c"…"` is a plain string after
    /// its letter.
    fn raw_string(&mut self) -> Option<Token> {
        let start = self.at;
        if start.checked_sub(1).is_some_and(|before| self.byte(before).is_ascii_alphanumeric() || self.byte(before) == b'_') {
            return None;
        }
        let marks = match (self.byte(start), self.byte(start + 1)) {
            (b'r', _) => start + 1,
            (_, b'r') => start + 2,
            _ => return None,
        };
        let hashes = self.text.get(marks..).map_or(0, |rest| rest.iter().take_while(|&&b| b == b'#').count());
        if self.byte(marks + hashes) != b'"' {
            return None;
        }
        let body = marks + hashes + 1;
        let mut close = vec![b'"'];
        close.extend(std::iter::repeat_n(b'#', hashes));
        let found = self.text.get(body..).and_then(|rest| rest.windows(close.len()).position(|w| w == close.as_slice()));
        let end = found.map_or(self.text.len(), |p| body + p);
        Some(self.token(TokenKind::Str { raw: true }, body, end, (end + close.len()).min(self.text.len())))
    }

    /// A plain string: a backslash takes the byte after it.
    fn string(&mut self) -> Token {
        let body = self.at + 1;
        let mut end = body;
        while end < self.text.len() && self.byte(end) != b'"' {
            end += if self.byte(end) == b'\\' { 2 } else { 1 };
        }
        let end = end.min(self.text.len());
        self.token(TokenKind::Str { raw: false }, body, end, (end + 1).min(self.text.len()))
    }

    /// A char literal; none when the quote opens a lifetime or a label.
    fn char_literal(&mut self) -> Option<Token> {
        let start = self.at;
        let end = self.char_end(start)?;
        Some(self.token(TokenKind::Char, start, end, end))
    }

    /// Where the char literal whose opening quote is at `quote` ends, past its closing quote.
    fn char_end(&self, quote: usize) -> Option<usize> {
        if self.byte(quote + 1) == b'\\' {
            // The byte after the backslash is part of the escape, even when it is a quote.
            let from = quote + 3;
            let window = self.text.get(from..(quote + 14).min(self.text.len()))?;
            let closed = window.iter().position(|&b| b == b'\'').map(|p| from + p + 1);
            return closed.or_else(|| self.long_escape_end(quote));
        }
        let width = match self.byte(quote + 1) {
            0..=0x7f => 1,
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            _ => 4,
        };
        (self.byte(quote + 1 + width) == b'\'').then_some(quote + width + 2)
    }

    /// Past the `'\u{…}'` at `quote` whose digits `_` separates: the one char literal with no length limit.
    fn long_escape_end(&self, quote: usize) -> Option<usize> {
        let digits = self.text.get(quote + 2..)?.strip_prefix(b"u{")?;
        let length = digits.iter().take_while(|&&b| b.is_ascii_hexdigit() || b == b'_').count();
        let close = quote + 4 + length;
        (self.text.get(close..close + 2) == Some(b"}'".as_slice())).then_some(close + 2)
    }
}

impl Iterator for Lexer<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        while self.at < self.text.len() {
            let start = self.at;
            let token = match self.byte(start) {
                b'#' => self.cfg_test(),
                b'/' => self.comment(),
                b'r' | b'b' | b'c' => self.raw_string(),
                b'"' => Some(self.string()),
                b'\'' => self.char_literal(),
                byte => delimiter(byte).map(|kind| self.token(kind, start, start + 1, start + 1)),
            };
            if token.is_some() {
                return token;
            }
            self.at = start + 1;
        }
        None
    }
}

/// The token of a byte that ends or groups items.
fn delimiter(byte: u8) -> Option<TokenKind> {
    match byte {
        b'{' | b'(' | b'[' => Some(TokenKind::Open(byte)),
        b'}' | b')' | b']' => Some(TokenKind::Close(byte)),
        b',' => Some(TokenKind::Comma),
        b';' => Some(TokenKind::Semicolon),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/release/brands/rust_lexer/tests.rs"]
mod tests;
