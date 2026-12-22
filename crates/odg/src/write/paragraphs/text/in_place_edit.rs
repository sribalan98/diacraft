//! The phases of keeping a paragraph's bytes for an edit that lies inside one run of raw text.

use super::{START, State, Token, walk};
use crate::write::paragraphs::runs::View;

/// The characters the two texts share at their head and tail, and what the edit puts between them.
pub(super) struct Span {
    pub(super) old_len: usize,
    pub(super) from: usize,
    pub(super) to: usize,
    pub(super) with: String,
    pub(super) delta: isize,
}

/// The text token the edit lies in.
pub(super) struct AtNode {
    pub(super) from: usize,
    to: usize,
    start_char: usize,
    token: usize,
    before: State,
}

/// The head and the tail the two share, in characters, found by walking both without building either as a list of characters.
pub(super) fn shared_span(old: &View, new: &View) -> Span {
    // The head and the tail the two share, in characters, found by walking both without building either as a list of characters.
    let (old_len, new_len) = (old.chars.chars().count(), new.chars.chars().count());
    let head = old.chars.chars().zip(new.chars.chars()).take_while(|(x, y)| x == y).count();
    let tail = old.chars.chars().rev().zip(new.chars.chars().rev()).take(old_len.min(new_len) - head).take_while(|(x, y)| x == y).count();
    let (from, to) = (head, old_len - tail);
    let byte_of = |s: &str, k: usize| s.char_indices().nth(k).map_or(s.len(), |(b, _)| b);
    let with = new.chars.get(byte_of(&new.chars, head)..byte_of(&new.chars, new_len - tail)).unwrap_or_default().to_owned();
    let delta = new_len as isize - old_len as isize;
    Span { old_len, from, to, with, delta }
}

/// The edit does not cross a boundary of a run, or lie at one, and the boundaries the model has now are those it had, moved by what the edit added.
#[expect(clippy::cast_sign_loss, reason = "a run boundary at or after the replaced span lies in the new text, so the shifted place is not negative")]
pub(super) fn runs_hold(old: &View, new: &View, span: &Span) -> bool {
    // The edit does not cross a boundary of a run, or lie at one, and the boundaries the model has now are those it had, moved by what the edit added.
    let bounds = |v: &View| -> Vec<usize> { v.runs.iter().map(|r| r.start).filter(|b| *b > 0).collect() };
    let (before, now) = (bounds(old), bounds(new));
    if before.iter().any(|&b| (span.from < b && b < span.to) || (span.from == span.to && b == span.from)) {
        return false;
    }
    let expected: Vec<usize> = before.iter().map(|&b| if b >= span.to { (b as isize + span.delta) as usize } else { b }).collect();
    expected == now
}

/// The span form: the replaced characters lie in one run of raw text, one character for one byte range. **Every text of the paragraph reads one character
/// for each it holds** (white space that collapses, a space the reader drops at the start or beside another, would put the characters after it off by
/// what it takes: the paragraph is then written whole), so the place of a character in a text is its offset in the paragraph as the reader counts.
pub(super) fn span_target(tokens: &[Token], span: &Span) -> Option<AtNode> {
    let mut char_at = 0usize;
    let mut state = START;
    let mut target: Option<AtNode> = None;
    for (at_token, t) in tokens.iter().enumerate() {
        match t {
            Token::Text { span: node_span, chars, reference } => {
                // A reference stands for a character in more than one byte: the characters and the bytes are not one to one.
                if *reference {
                    return None;
                }
                let before = state;
                if walk(chars, &mut state) != chars.len() {
                    return None;
                }
                // An insertion at the start of a node is at a boundary, unless the node is the paragraph's first thing: then it is the start of the
                // paragraph and nothing is before it.
                let at_start = span.from == 0 && at_token == 0;
                if span.from >= char_at && span.to <= char_at + chars.len() && (span.from < span.to || span.from > char_at || at_start) {
                    target = target.or(Some(AtNode { from: node_span.0, to: node_span.1, start_char: char_at, token: at_token, before }));
                }
                char_at += chars.len();
            }
            // A field's characters are counted as they are written, which is as they read only when they hold no white space the reader collapses.
            Token::Field { chars, .. } => {
                if walk(chars, &mut state) != chars.len() {
                    return None;
                }
                char_at += chars.len();
            }
            Token::Element(space) => {
                char_at += space.len();
                state = (false, false);
            }
            Token::SpanOpen { .. } | Token::SpanClose { .. } | Token::Mark { .. } => {}
        }
    }
    target
}

/// A node that is not in the part, or is not text, is no node to edit in place: the paragraph is written whole, and no text is made of nothing.
pub(super) fn text_node<'a>(bytes: &'a [u8], tokens: &'a [Token], at: &AtNode) -> Option<(&'a str, &'a [char])> {
    // A node that is not in the part, or is not text, is no node to edit in place: the paragraph is written whole, and no text is made of nothing.
    let node = bytes.get(at.from..at.to).and_then(|b| std::str::from_utf8(b).ok())?;
    let Some(Token::Text { chars: held, .. }) = tokens.get(at.token) else { return None };
    Some((node, held.as_slice()))
}

/// The characters after the node read as they did: the node ends in the state it ended in. What the edit puts is read the same wherever it stands (a first
/// or last space of it is `text:s`), and what is left of the node on each side of it reads as it did unless the edit takes the character before it. **An
/// edit that puts text and takes every character to the paragraph's end** (nothing but the ends of spans follows the node) leaves nothing after it to read, so
/// how the node ended does not matter: it takes the space that ends the paragraph, and the span stays.
pub(super) fn after_node_reads_same(tokens: &[Token], held: &[char], at: &AtNode, span: &Span) -> Option<bool> {
    let (a_chars, b_chars) = (span.from - at.start_char, span.to - at.start_char);
    let (head_chars, tail_chars) = (held.get(..a_chars)?, held.get(b_chars..)?);
    let mut was = at.before;
    walk(held, &mut was);
    let mut now = at.before;
    if walk(head_chars, &mut now) != head_chars.len() {
        return None;
    }
    if !span.with.is_empty() {
        now = (false, false);
    }
    let ends_the_paragraph = span.to == span.old_len && tokens.iter().skip(at.token + 1).all(|t| matches!(t, Token::SpanClose { .. }));
    if !(ends_the_paragraph && !span.with.is_empty()) && (walk(tail_chars, &mut now) != tail_chars.len() || now != was) {
        return None;
    }
    Some(ends_the_paragraph)
}

/// Bytes of the characters before and after the edit inside the node.
pub(super) fn node_range(node: &str, at: &AtNode, span: &Span) -> (usize, usize) {
    // Bytes of the characters before and after the edit inside the node.
    let at_byte = |k: usize| node.char_indices().nth(k).map_or(node.len(), |(b, _)| b);
    (at_byte(span.from - at.start_char), at_byte(span.to - at.start_char))
}

/// **The white space that ends the paragraph goes with the characters the edit replaces when the edit reaches the paragraph's last one**
/// (a span's trailing space stayed after the new text, invisible, and the next read of it was right). The reader drops white space at the paragraph's end that lays the
/// file out, so the characters the model has stop before it, and what the node holds after them is that space and nothing else: the bytes the edit replaces go on to the
/// node's end. A run of spaces alone is a character of the model, and is replaced only when the edit takes it. Only where nothing but the ends of spans follows the
/// node (no element, no text, no field).
pub(super) fn trailing_space(node: &str, (a, mut b): (usize, usize), ends_the_paragraph: bool) -> (usize, usize) {
    if ends_the_paragraph {
        b = node.len();
    }
    (a, b)
}
