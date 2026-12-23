//! The walk of a paragraph's language runs.

use diacraft_doc::lang::Effective;
use diacraft_proof::Span;

/// The language runs of a paragraph, asked for characters in ascending order: the place in the runs is kept from one to the next, so that the words and the runs are walked together.
pub(super) struct Runs<'a> {
    spans: &'a [Span],
    next: usize,
    /// The runs looked at.
    pub(super) looked: usize,
}

impl<'a> Runs<'a> {
    pub(super) fn of(spans: &'a [Span]) -> Runs<'a> {
        Runs { spans, next: 0, looked: 0 }
    }

    /// The language of the character `at`, which is not before the last one asked for.
    pub(super) fn at(&mut self, at: usize) -> Option<&'a Effective> {
        while let Some(span) = self.spans.get(self.next) {
            self.looked += 1;
            if at < span.range.end {
                return span.range.contains(&at).then_some(&span.language);
            }
            self.next += 1;
        }
        None
    }
}
