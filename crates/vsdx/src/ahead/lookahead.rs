//! What the read keeps of the work ahead: the parts it plans to ask for, in order, and what is set aside for each that is asked for.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use super::Ahead;

/// The most parts that are in flight at once, for each thread: the read is the one thread that builds the model, and the threads are to keep ahead of it, not to hold trees.
const IN_FLIGHT_PER_THREAD: usize = 2;

/// What the read keeps of the work ahead: the parts it plans to ask for, in order, and what is set aside for each that is asked for.
pub(crate) struct Lookahead<'p> {
    pub(super) ahead: Arc<Ahead>,
    pub(super) plan: VecDeque<(String, &'p [u8])>,
    pub(super) reserved: HashMap<String, u64>,
    /// The most parts in flight at once.
    pub(super) window: usize,
    /// The work ahead is over: the budget took back what it set aside, so the memory left is not to be spent on trees that are not wanted yet.
    pub(super) stopped: bool,
}

impl<'p> Lookahead<'p> {
    pub(crate) fn new(ahead: Arc<Ahead>, workers: usize) -> Lookahead<'p> {
        Lookahead {
            ahead,
            plan: VecDeque::new(),
            reserved: HashMap::new(),
            window: workers.saturating_mul(IN_FLIGHT_PER_THREAD).max(1),
            stopped: false,
        }
    }

    /// The work is over (the budget has paid out what was set aside, after the work let go of everything): nothing more is asked for.
    pub(super) fn stop(&mut self) {
        self.stopped = true;
        self.plan.clear();
        self.reserved.clear();
        self.ahead.cancel_queued();
    }
}
