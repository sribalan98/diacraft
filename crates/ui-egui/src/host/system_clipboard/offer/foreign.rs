//! The read of another program's formats.

use std::collections::VecDeque;

use super::super::ShapesOffer;
use super::super::external::Candidate;
use super::{Deferred, Phase};

/// The read of another program's formats.
#[derive(Debug)]
pub(super) struct Foreign {
    /// The formats still to try, best first, without the list of files.
    pub(super) candidates: VecDeque<Candidate>,
    /// The list of files, read before the others and taken only when it holds a picture (the ruling on Q8).
    pub(super) probe: Option<Candidate>,
    /// What the list of files gave, used when no format above it gives content.
    pub(super) deferred: Option<Deferred>,
    /// The names listed when the read began, sorted.
    pub(super) listed: Vec<String>,
    /// Why the formats tried held nothing, or why a format there is not read.
    pub(super) why: Option<String>,
    /// Why the first format passed over could not be pasted, said when nothing is.
    pub(super) passed: Option<String>,
    pub(super) phase: Phase,
}

impl Foreign {
    /// Passes over the format read: the next is tried, and `why` is said when nothing is pasted, unless an earlier format's words are kept.
    pub(super) fn pass(&mut self, why: String) {
        self.passed = self.passed.take().or(Some(why));
    }

    /// Ends the read once no format is left to try: with what the list of files gave if it held no picture, else with the reasons the formats gave.
    pub(super) fn finish(&mut self, before: Option<u64>) -> Option<ShapesOffer> {
        if self.probe.is_some() || !self.candidates.is_empty() {
            return None;
        }
        match self.deferred.take() {
            Some(Deferred::Content(found)) => {
                self.phase = match before {
                    Some(before) => Phase::Counted { before, found },
                    None => Phase::Listing { found },
                };
                None
            }
            Some(Deferred::Nothing(why)) => {
                self.why = self.why.take().or(why);
                Some(self.nothing())
            }
            Some(Deferred::Offer(offer)) => Some(offer),
            None => Some(self.nothing()),
        }
    }

    /// What a read that pasted nothing says: why the first format passed over could not be pasted, else why the formats held nothing or were not read.
    fn nothing(&mut self) -> ShapesOffer {
        self.passed.take().or_else(|| self.why.take()).map_or(ShapesOffer::Other, ShapesOffer::Refused)
    }
}
