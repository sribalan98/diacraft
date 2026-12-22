//! What a search found, and what it cost.

use super::{Group, MAX_KEYWORD_BYTES, MAX_SEARCHED_BYTES, MAX_SEARCHED_MASTERS, Stop};

/// What a search found, and what it cost.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub groups: Vec<Group>,
    /// All the masters that matched, listed or not.
    pub matches: usize,
    /// The masters in `groups`: at most [`MAX_LISTED`](crate::stencil::catalogue::search::MAX_LISTED).
    pub listed: usize,
    /// The masters looked at.
    pub searched: usize,
    /// The masters of all the stencils: what `searched` falls short of when the search stopped.
    pub total: usize,
    /// Why the search stopped before the last master, if it did.
    pub stopped: Option<Stop>,
    /// The words compared with the query's: the work, counted.
    pub tokens: u64,
    /// The bytes of names and search words charged.
    pub bytes: usize,
    /// The masters whose search words were longer than [`MAX_KEYWORD_BYTES`] and were read to there.
    pub keywords_cut: usize,
}

impl Outcome {
    /// What the search says in words about itself: nothing when it was whole and everything was listed.
    pub fn notes(&self) -> Vec<String> {
        let mut notes = Vec::new();
        if let Some(stop) = self.stopped {
            let what = match stop {
                Stop::Masters => format!("{MAX_SEARCHED_MASTERS} masters"),
                Stop::Bytes => format!("{} MiB of names and search words", MAX_SEARCHED_BYTES / (1024 * 1024)),
            };
            notes.push(format!(
                "the search looked at {} of {} masters and stopped: it reads at most {what}, so the masters after them were not searched; open fewer stencils or close the large ones",
                self.searched, self.total
            ));
        }
        if self.matches > self.listed {
            notes.push(format!("{} masters match and the first {} are listed: give more words to narrow the search", self.matches, self.listed));
        }
        if self.keywords_cut > 0 {
            notes.push(format!(
                "{} masters have search words longer than {MAX_KEYWORD_BYTES} bytes, of which the first {MAX_KEYWORD_BYTES} bytes were read",
                self.keywords_cut
            ));
        }
        notes
    }
}
