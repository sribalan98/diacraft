//! What a Rust text holds, for the checks that read code: the spans of its comments, literals and `#[cfg(test)]` blocks.

use super::{Lexer, Token, TokenKind};

/// The words whose item or statement may write commas before its block, in generics, `where` clauses and types.
const ITEM_WORDS: [&[u8]; 12] = [b"async", b"const", b"enum", b"extern", b"fn", b"impl", b"let", b"static", b"struct", b"trait", b"union", b"unsafe"];

/// The spans of a Rust source: comments, string literals (their bodies), `#[cfg(test)]` blocks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RustSpans {
    pub comments: Vec<(usize, usize)>,
    pub strings: Vec<(usize, usize)>,
    /// The block of each `#[cfg(test)]` that has one, from its `{` to its `}`.
    pub tests: Vec<(usize, usize)>,
    /// Char literals, their quotes included.
    pub chars: Vec<(usize, usize)>,
}

/// A `#[cfg(test)]` that waits for its block.
#[derive(Clone, Copy)]
struct Waiting {
    /// How many groups were open around it.
    nest: usize,
    /// Whether it marks an item or a statement: the commas of those do not end it. A field, a variant, a match arm or an argument
    /// ends at its comma.
    item: bool,
}

pub fn rust_spans(t: &[u8]) -> RustSpans {
    let mut spans = RustSpans::default();
    let mut nest = 0usize;
    // the attribute that waits for its block, and the block it opened, with the groups open around that block
    let mut waiting: Option<Waiting> = None;
    let mut open: Option<(usize, usize)> = None;
    for Token { kind, start, end } in Lexer::new(t) {
        match kind {
            TokenKind::Comment => spans.comments.push((start, end)),
            TokenKind::Str { .. } => spans.strings.push((start, end)),
            TokenKind::Char => spans.chars.push((start, end)),
            TokenKind::CfgTest => waiting = Some(Waiting { nest, item: begins_item(t, end) }),
            TokenKind::Semicolon if open.is_none() => waiting = None,
            TokenKind::Comma if waiting.is_some_and(|w| !w.item && w.nest == nest) => waiting = None,
            TokenKind::Open(byte) => {
                if byte == b'{' && waiting.is_some() && open.is_none() {
                    open = Some((start, nest));
                    waiting = None;
                }
                nest += 1;
            }
            TokenKind::Close(byte) => {
                nest = nest.saturating_sub(1);
                // the group around the attribute closed: it marked the last thing in that group
                if waiting.is_some_and(|w| nest < w.nest) {
                    waiting = None;
                }
                if let Some((from, around)) = open
                    && byte == b'}'
                    && around == nest
                {
                    spans.tests.push((from, end));
                    open = None;
                }
            }
            _ => {}
        }
    }
    spans
}

/// Whether what follows an attribute at `at` begins with one of [`ITEM_WORDS`], after blank space, comments, more attributes and
/// `pub` with its scope.
fn begins_item(t: &[u8], mut at: usize) -> bool {
    let mut public = false;
    loop {
        let rest = t.get(at..).unwrap_or_default();
        match rest {
            [byte, ..] if byte.is_ascii_whitespace() => at += 1,
            [b'/', b'/' | b'*', ..] => at += Lexer::new(rest).next().map_or(rest.len(), |comment| comment.end),
            [b'#', b'[', ..] => at += 1 + rest.get(1..).map_or(0, group_end),
            [b'(', ..] if public => at += group_end(rest),
            _ => {
                let word = rest.split(|&b| !(b.is_ascii_alphanumeric() || b == b'_')).next().unwrap_or_default();
                if word != b"pub" {
                    return ITEM_WORDS.contains(&word);
                }
                public = true;
                at += word.len();
            }
        }
    }
}

/// Where the group that opens `t` ends, past its closing delimiter.
fn group_end(t: &[u8]) -> usize {
    let mut nest = 0usize;
    for Token { kind, end, .. } in Lexer::new(t) {
        match kind {
            TokenKind::Open(_) => nest += 1,
            TokenKind::Close(_) if nest <= 1 => return end,
            TokenKind::Close(_) => nest -= 1,
            _ => {}
        }
    }
    t.len()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/xtask/src/release/brands/rust_lexer/spans/tests.rs"]
mod tests;
