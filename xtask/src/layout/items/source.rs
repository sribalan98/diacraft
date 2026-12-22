//! The text being scanned with its mask, its comments and the starts of its lines.

use super::{Item, head};
use crate::layout::items::kind::Kind;
use crate::layout::items::refusal::Refusal;
use crate::release::brands::rust_lexer::rust_spans;
use std::ops::Range;

/// The most bytes of a file the scan reads.
pub const MOST_BYTES: usize = 16 << 20;

/// The text being scanned with its mask, its comments and the starts of its lines.
pub(super) struct Source<'a> {
    text: &'a str,
    pub(super) mask: Vec<u8>,
    comments: Vec<(usize, usize)>,
    lines: Vec<usize>,
}

impl<'a> Source<'a> {
    pub(super) fn new(text: &'a str) -> Result<Source<'a>, Refusal> {
        let lines = std::iter::once(0).chain(text.bytes().enumerate().filter(|&(_, b)| b == b'\n').map(|(i, _)| i + 1)).collect();
        let mut src = Source { text, mask: text.as_bytes().to_vec(), comments: Vec::new(), lines };
        if text.len() > MOST_BYTES {
            return Err(src.refusal(0, format!("is {} bytes, more than the {MOST_BYTES} the scan reads", text.len())));
        }
        if let Some(at) = text.find('\r') {
            return Err(src.refusal(at, "has a carriage return"));
        }
        let spans = rust_spans(text.as_bytes());
        for &(start, end) in &spans.comments {
            if !closed_comment(text.as_bytes().get(start..end).unwrap_or_default()) {
                return Err(src.refusal(start, "a block comment is not closed"));
            }
        }
        if let Some(&(start, _)) = spans.strings.iter().find(|&&(_, end)| end >= text.len()) {
            return Err(src.refusal(start, "a string is not closed"));
        }
        let literals = spans.comments.iter().chain(&spans.strings).chain(&spans.chars);
        for &(start, end) in literals {
            for byte in src.mask.get_mut(start..end).unwrap_or_default() {
                if *byte != b'\n' {
                    *byte = b' ';
                }
            }
        }
        src.comments = spans.comments;
        Ok(src)
    }

    fn line(&self, at: usize) -> usize {
        self.lines.partition_point(|&start| start <= at)
    }

    fn refusal(&self, at: usize, why: impl Into<String>) -> Refusal {
        Refusal { line: self.line(at), why: why.into() }
    }

    /// The first byte at or after `at` that is not white space.
    fn skip_space(&self, at: usize) -> usize {
        let rest = self.text.as_bytes().get(at..).unwrap_or_default();
        at + rest.iter().take_while(|b| b.is_ascii_whitespace()).count()
    }

    /// The first byte of code at or after `at`.
    pub(super) fn next_code(&self, at: usize) -> Option<usize> {
        let rest = self.mask.get(at..).unwrap_or_default();
        rest.iter().position(|b| !b.is_ascii_whitespace()).map(|p| at + p)
    }

    /// The comment that starts at `at`.
    fn comment_at(&self, at: usize) -> Option<(usize, usize)> {
        let index = self.comments.partition_point(|c| c.0 < at);
        self.comments.get(index).copied().filter(|c| c.0 == at)
    }

    fn comments_in(&self, from: usize, to: usize) -> &[(usize, usize)] {
        let first = self.comments.partition_point(|c| c.0 < from);
        let past = self.comments.partition_point(|c| c.0 < to);
        self.comments.get(first..past.max(first)).unwrap_or_default()
    }

    fn comment_text(&self, comment: (usize, usize)) -> &str {
        self.text.get(comment.0..comment.1).unwrap_or_default()
    }

    /// Whether the comment documents what follows it.
    fn is_doc(&self, comment: (usize, usize)) -> bool {
        let text = self.comment_text(comment);
        (text.starts_with("///") && !text.starts_with("////")) || (text.starts_with("/**") && !text.starts_with("/***") && text.len() > 4)
    }

    /// Whether the comment documents the file or module around it.
    fn is_inner_doc(&self, comment: (usize, usize)) -> bool {
        let text = self.comment_text(comment);
        text.starts_with("//!") || text.starts_with("/*!")
    }

    /// Whether the white space and comments of `from..to` hold a blank line.
    fn blank(&self, from: usize, to: usize) -> bool {
        let mut newlines = 0;
        self.text.as_bytes().get(from..to).unwrap_or_default().iter().any(|&b| {
            newlines = match b {
                b'\n' => newlines + 1,
                b' ' | b'\t' => newlines,
                _ => 0,
            };
            newlines > 1
        })
    }

    /// Past the comments that follow `at` on its own line.
    fn same_line_comments(&self, at: usize) -> usize {
        let mut end = at;
        while let Some(comment) = self.comments_in(end, self.text.len()).first().copied() {
            let between = self.text.get(end..comment.0).unwrap_or_default();
            if !between.chars().all(|c| c == ' ' || c == '\t') {
                break;
            }
            end = comment.1;
        }
        end
    }

    /// The last of the ordinary comments that run from `first` with no blank line between them.
    fn run_end(&self, first: (usize, usize)) -> usize {
        let mut end = first.1;
        while let Some(next) = self.comment_at(self.skip_space(end)) {
            if self.blank(end, next.0) || self.is_doc(next) || self.is_inner_doc(next) {
                break;
            }
            end = next.1;
        }
        end
    }

    /// Past the last inner doc comment, inner attribute or comment block that stands alone at the head of the file.
    pub(super) fn preamble_end(&self) -> Result<usize, Refusal> {
        let mut end = 0;
        loop {
            let at = self.skip_space(end);
            if let Some(comment) = self.comment_at(at) {
                if self.is_inner_doc(comment) {
                    end = comment.1;
                    continue;
                }
                if !self.is_doc(comment) {
                    let run = self.run_end(comment);
                    let after = self.skip_space(run);
                    let inner = self.comment_at(after).is_some_and(|c| self.is_inner_doc(c)) || self.mask_starts(after, b"#!");
                    if self.blank(run, after) || after >= self.text.len() || inner {
                        end = run;
                        continue;
                    }
                }
            } else if self.mask_starts(at, b"#!") {
                let past = head::inner_attribute(&self.mask, at).map_err(|fault| self.refusal(fault.at, fault.why))?;
                end = self.same_line_comments(past);
                continue;
            }
            return Ok(end);
        }
    }

    fn mask_starts(&self, at: usize, what: &[u8]) -> bool {
        self.mask.get(at..).is_some_and(|rest| rest.starts_with(what))
    }

    /// Where the comments between two items part: the end of the previous item, then the start of the next one. `item_before` says that
    /// an item precedes the gap (not the preamble), and `next` is the next item's code, or the text's length after the last item. With
    /// `strict`, a comment that could belong to either neighbour is refused.
    pub(super) fn split_gap(&self, before: usize, next: usize, item_before: bool, strict: bool) -> Result<(usize, usize), Refusal> {
        let comments = self.comments_in(before, next);
        let Some(&first) = comments.first() else { return Ok((before, next)) };
        if !item_before || self.blank(before, first.0) || self.is_doc(first) {
            return Ok((before, first.0));
        }
        let mut last = 0;
        while let (Some(a), Some(b)) = (comments.get(last), comments.get(last + 1)) {
            if self.blank(a.1, b.0) {
                break;
            }
            last += 1;
        }
        let run = comments.get(last).copied().unwrap_or(first);
        let touches_next = last + 1 == comments.len() && !self.blank(run.1, next);
        if strict && touches_next && next < self.text.len() {
            return Err(self.refusal(first.0, "a comment touches the items before and after it: a blank line must say which it belongs to"));
        }
        Ok((run.1, comments.get(last + 1).map_or(next, |c| c.0)))
    }

    /// The item whose code starts at `at`, with the comments above it, after an item that ends at `end`.
    pub(super) fn item(&self, at: usize) -> Result<(Item, usize), Refusal> {
        let head = head::item(self.text, &self.mask, at).map_err(|fault| self.refusal(fault.at, fault.why))?;
        let words = |range: &Range<usize>| self.text.get(range.clone()).map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "));
        let self_type = head.self_type.as_ref().and_then(words);
        let name = if head.kind == Kind::Impl { self_type.clone() } else { words(&head.name) };
        let item = Item {
            kind: head.kind,
            name: name.unwrap_or_default(),
            self_type,
            trait_impl: head.trait_impl,
            public: head.public,
            test: head.test,
            gated: head.gated,
            macro_use: head.macro_use,
            span: at..head.end,
            code: at..head.end,
            line: self.line(head.keyword),
        };
        Ok((item, self.same_line_comments(head.end)))
    }
}

/// Whether the comment `text` is closed: a line comment always is, a block comment when each `/*` in it has its `*/`.
fn closed_comment(text: &[u8]) -> bool {
    if !text.starts_with(b"/*") {
        return true;
    }
    let (mut open, mut i) = (0usize, 0usize);
    while i < text.len() {
        let rest = text.get(i..).unwrap_or_default();
        if rest.starts_with(b"/*") {
            open += 1;
            i += 2;
        } else if rest.starts_with(b"*/") {
            open = open.saturating_sub(1);
            i += 2;
        } else {
            i += 1;
        }
    }
    open == 0
}
