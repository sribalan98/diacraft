//! The test and proof code of one file: what each attribute that keeps its item for a test or proof build gates.

use crate::code::i18n::source::tokens;
use crate::layout::gate::{self, Gate};
use crate::release::brands::rust_lexer::rust_spans;

/// What a gated attribute stands before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Gated {
    /// A module with its body, and the lines it takes from its first attribute to its closing brace.
    Module {
        name: String,
        lines: usize,
    },
    /// `mod name;`
    Declaration,
    Item,
}

/// One gated item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Mark {
    pub(crate) gate: Gate,
    pub(crate) what: Gated,
    /// The line (from 1) of its first attribute.
    pub(crate) line: usize,
}

/// The gates of one file.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Marks {
    /// The gate that the inner attributes at the file's top level put on the whole file.
    pub(crate) file: Option<Gate>,
    /// The gated items, each once, none inside a gated module.
    pub(crate) marks: Vec<Mark>,
}

/// The code with its comments and literals blanked, byte for byte.
fn blanked(text: &str) -> Vec<u8> {
    let mut mask = text.as_bytes().to_vec();
    let spans = rust_spans(text.as_bytes());
    for &(start, end) in spans.comments.iter().chain(&spans.strings).chain(&spans.chars) {
        for byte in mask.get_mut(start..end).unwrap_or_default() {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    }
    mask
}

/// The first byte at or after `at` that is not white space.
fn skip_space(mask: &[u8], at: usize) -> usize {
    at + mask.get(at..).unwrap_or_default().iter().take_while(|b| b.is_ascii_whitespace()).count()
}

/// Past the delimiter that closes the one at `open`.
fn close(mask: &[u8], open: usize) -> Result<usize, String> {
    let mut depth = 0usize;
    for (at, &byte) in mask.iter().enumerate().skip(open) {
        match byte {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Ok(at + 1);
                }
            }
            _ => {}
        }
    }
    Err("the delimiters do not balance".to_owned())
}

/// Whether an attribute starts at `at`: whether it is an inner one (`#!`), and where its `[` is.
fn opening(mask: &[u8], at: usize) -> Option<(bool, usize)> {
    match (mask.get(at), mask.get(at + 1), mask.get(at + 2)) {
        (Some(b'#'), Some(b'['), _) => Some((false, at + 1)),
        (Some(b'#'), Some(b'!'), Some(b'[')) => Some((true, at + 2)),
        _ => None,
    }
}

/// The word at `at`, past white space, and where it ends.
fn word(mask: &[u8], at: usize) -> (&[u8], usize) {
    let start = skip_space(mask, at);
    let length = mask.get(start..).unwrap_or_default().iter().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_').count();
    (mask.get(start..start + length).unwrap_or_default(), start + length)
}

/// What follows the attributes that end at `end`, and where to read on.
fn follows(text: &str, mask: &[u8], end: usize, lines: &[usize], line: usize) -> Result<(Gated, usize), String> {
    let (mut name, mut past) = word(mask, end);
    if name == b"pub" {
        if mask.get(skip_space(mask, past)) == Some(&b'(') {
            past = close(mask, skip_space(mask, past))?;
        }
        (name, past) = word(mask, past);
    }
    if name != b"mod" {
        return Ok((Gated::Item, end));
    }
    let (named, past) = word(mask, past);
    let at = skip_space(mask, past);
    if mask.get(at) != Some(&b'{') {
        return Ok((Gated::Declaration, at));
    }
    let closed = close(mask, at)?;
    let name = text.get(past - named.len()..past).unwrap_or_default().to_owned();
    let count = lines.partition_point(|&start| start < closed).saturating_sub(line) + 1;
    Ok((Gated::Module { name, lines: count }, closed))
}

/// The gates of the file `text`. The error says why it cannot be read.
pub(crate) fn of(text: &str) -> Result<Marks, String> {
    let mask = blanked(text);
    let lines: Vec<usize> = std::iter::once(0).chain(text.bytes().enumerate().filter(|&(_, b)| b == b'\n').map(|(i, _)| i + 1)).collect();
    let mut found = Marks::default();
    let (mut at, mut depth) = (0usize, 0usize);
    while let Some(&byte) = mask.get(at) {
        match (byte, opening(&mask, at)) {
            (b'{', _) => depth += 1,
            (b'}', _) => depth = depth.saturating_sub(1),
            (_, Some((inner, mut open))) => {
                let start = at;
                let mut gate = None;
                let end = loop {
                    let end = close(&mask, open)?;
                    let body = tokens(text.get(open + 1..end - 1).unwrap_or_default()).0;
                    gate = gate::stronger(gate, gate::of(&body).or_else(|| gate::added(&body)));
                    match opening(&mask, skip_space(&mask, end)) {
                        Some((false, next)) if !inner => open = next,
                        _ => break end,
                    }
                };
                at = end;
                if inner {
                    if depth == 0 {
                        found.file = gate::stronger(found.file, gate);
                    }
                } else if let Some(gate) = gate {
                    let line = lines.partition_point(|&from| from <= start);
                    let (what, past) = follows(text, &mask, end, &lines, line)?;
                    found.marks.push(Mark { gate, what, line });
                    at = past;
                }
                continue;
            }
            _ => {}
        }
        at += 1;
    }
    Ok(found)
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/marks/tests.rs"]
mod tests;
