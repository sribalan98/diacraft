//! What the window keeps of the stencil files it waits for.

use std::collections::VecDeque;

use super::{PersonDrop, Waiting};

/// What the window keeps of the stencil files it waits for.
#[derive(Default)]
pub struct Fetching {
    /// The stencils the host was told to fetch and has not given back yet.
    pub(super) in_flight: Vec<&'static str>,
    /// The command that waits for a file (`None`: none).
    pub(crate) waiting: Option<Waiting>,
    /// The number of times the command now running has been run again (0 outside a re-run).
    pub(crate) rerun: u8,
    /// While the command that runs is a drop a person made: that drop, so that a wait keeps it.
    pub(crate) person_drop: Option<PersonDrop>,
    /// How many files have come, or failed, in this window's life: a preview worked out before one came is worked out again.
    pub(crate) arrivals: u64,
    /// A new drawing or a file that waits for several stencils' files, with the card (`stencil_wait.rs`).
    pub(crate) gathering: Option<crate::stencils::stencil_wait::Gathering>,
    /// The number of times the file now being read has been read again after it waited (0 otherwise).
    pub(crate) open_reruns: u8,
    /// The stencils whose files the drawing that opened is to have fetched, in order, and the one on its way.
    pub(super) prefetch: VecDeque<&'static str>,
    pub(super) prefetching: Option<&'static str>,
}

impl Fetching {
    /// Whether a command, a new drawing or a file waits for a file.
    pub(crate) fn is_waiting(&self) -> bool {
        self.waiting.is_some() || self.gathering.is_some()
    }
}
