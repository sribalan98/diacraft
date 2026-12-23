//! The zero-width things of a paragraph by where they stand, in the order read: what tells which of those at the two ends of an element round characters stood inside it.

use diacraft_doc::{RawNode, read_here};

/// The places, in characters, of the elements that show none and of the marks. Both are read in the order of the text, so each list is sorted.
#[derive(Default)]
pub(super) struct Ends {
    empties: Vec<usize>,
    marks: Vec<usize>,
    /// The elements round characters that closed while a space that may go stood at the end of what was read, one for each, so no more than the spans.
    late: Vec<Late>,
}

/// An element round characters that ends sooner should the space at its end go: where it stands among the spans, how many of each zero-width thing had been read when it
/// opened and when it closed, and the place it starts at.
pub(super) struct Late {
    pub(super) span: usize,
    pub(super) before: [usize; 2],
    pub(super) upto: [usize; 2],
    pub(super) from: usize,
}

impl Ends {
    /// An element with no character stands at `at`.
    pub(super) fn empty(&mut self, at: usize) {
        self.empties.push(at);
    }

    /// A mark (`Piece::Raw`) stands at `at`.
    pub(super) fn mark(&mut self, at: usize) {
        self.marks.push(at);
    }

    /// How many elements of no character and how many marks have been read.
    pub(super) fn so_far(&self) -> [usize; 2] {
        [self.empties.len(), self.marks.len()]
    }

    /// The element that will be the span `span`, opened when `before` of each had been read and over the characters from `from`, closes after a space that may go.
    pub(super) fn may_end_sooner(&mut self, span: usize, before: [usize; 2], from: usize) {
        let upto = self.so_far();
        self.late.push(Late { span, before, upto, from });
    }

    /// The elements noted by [`Ends::may_end_sooner`], taken once the paragraph has been read.
    pub(super) fn take_late(&mut self) -> Vec<Late> {
        std::mem::take(&mut self.late)
    }

    /// Forgets all but the first `[empties, marks]`, and what was noted of the spans from `spans` on: what stands in an element held whole is no part of the paragraph.
    pub(super) fn cut_back(&mut self, [empties, marks]: [usize; 2], spans: usize) {
        self.empties.truncate(empties);
        self.marks.truncate(marks);
        // They were noted in the order of their spans, so those of the spans that go are the last: nothing else is looked at.
        while self.late.last().is_some_and(|late| late.span >= spans) {
            self.late.pop();
        }
    }

    /// For an element over the characters from `from` to `to`, opened when `before` of each had been read: how many of each stand inside it at its first place, then how many at its last, as the
    /// nodes the element holds them in ([`read_here`]). `None` when none does.
    pub(super) fn counts(&self, before: [usize; 2], from: usize, to: usize) -> Option<Vec<RawNode>> {
        self.counts_until(before, self.so_far(), from, to)
    }

    /// [`Ends::counts`] of an element that closed when `upto` of each had been read.
    pub(super) fn counts_until(&self, before: [usize; 2], upto: [usize; 2], from: usize, to: usize) -> Option<Vec<RawNode>> {
        let inside = [self.empties.get(before[0]..upto[0]).unwrap_or_default(), self.marks.get(before[1]..upto[1]).unwrap_or_default()];
        let first = inside.map(|places| places.partition_point(|&at| at <= from));
        let last = inside.map(|places| places.len() - places.partition_point(|&at| at < to));
        let all = [first, last].concat();
        all.iter().any(|&n| n > 0).then(|| all.iter().map(|&n| read_here(n)).collect())
    }
}
