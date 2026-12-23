//! What a paragraph written whole was, for the style of a run whose row changed to be made from the style the file's run had: the old paragraph (its runs and their rows), the style the span of each of its runs names, and the characters the old and the new text share at the head and at the tail.

use super::super::runs::{Props, View};

/// What a paragraph written whole was, for the style of a run whose row changed to be made from the style the file's run had: the old paragraph (its runs and their
/// rows), the style the span of each of its runs names, and the characters the old and the new text share at the head and at the tail.
pub(super) struct Base<'a> {
    pub(super) old: &'a View,
    pub(super) styles: &'a [Option<String>],
    head: usize,
    tail: usize,
    old_len: usize,
    new_len: usize,
    /// The styles of the file the paragraph may edit where they stand (`Editor::in_place_styles`).
    pub(super) in_place: std::collections::HashSet<String>,
}

impl<'a> Base<'a> {
    pub(super) fn new(old: &'a View, new: &View, styles: &'a [Option<String>]) -> Base<'a> {
        let (old_len, new_len) = (old.chars.chars().count(), new.chars.chars().count());
        let head = old.chars.chars().zip(new.chars.chars()).take_while(|(a, b)| a == b).count();
        let tail =
            old.chars.chars().rev().zip(new.chars.chars().rev()).take(old_len.min(new_len).saturating_sub(head)).take_while(|(a, b)| a == b).count();
        Base { old, styles, head, tail, old_len, new_len, in_place: std::collections::HashSet::new() }
    }

    /// The character of the old text a character of the new text stands in the place of: the same one in the head the two share, the one the same distance from the
    /// end in the tail, and the first that was changed in between.
    fn old_place(&self, new_at: usize) -> Option<usize> {
        let last = self.old_len.checked_sub(1)?;
        let place = if new_at < self.head {
            new_at
        } else if new_at.saturating_add(self.tail) >= self.new_len {
            new_at.saturating_add(self.old_len).saturating_sub(self.new_len)
        } else {
            self.head
        };
        Some(place.min(last))
    }

    /// The style and the row of the run of the old paragraph that the run of the new one starting at the character `start` stands in the place of, when the run
    /// has a row that writes attributes and its whole is in one span that names a style.
    pub(super) fn run_at(&self, start: usize) -> Option<(&'a str, &'a Props)> {
        let place = self.old_place(start)?;
        let at = self.old.runs.partition_point(|r| r.end <= place);
        let run = self.old.runs.get(at).filter(|r| r.start <= place)?;
        let props = run.props.as_deref().filter(|p| p.writes())?;
        Some((self.styles.get(at)?.as_deref()?, props))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/base/tests.rs"]
mod tests;
