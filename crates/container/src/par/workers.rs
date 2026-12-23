//! The workers of a lane, as counts that each step changes in one hold of the lock (the harness of `kani_proofs.rs` runs every order of the steps on them): **workers started, and workers that hold no task** (started and not yet looking for one, waiting for one, or with a result made and not yet looking again).

/// The workers of a lane, as counts that each step changes in one hold of the lock (the harness of `kani_proofs.rs` runs every order of the steps on them): **workers
/// started, and workers that hold no task** (started and not yet looking for one, waiting for one, or with a result made and not yet looking again). A worker is busy only from when
/// it takes a task to when its result is made, so the tasks waiting that the free workers do not cover are the ones that need a new worker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Workers {
    pub(crate) started: usize,
    pub(crate) free: usize,
}

impl Workers {
    /// Whether a task given when `queued` tasks wait (it among them) needs a worker started: more wait than the free workers take, and the count allows one more than `started`.
    pub(crate) fn wants_one(self, queued: usize, most: usize) -> bool {
        queued > self.free && self.started < most
    }

    /// A worker was started: free until it takes a task, which it looks for when it starts.
    pub(crate) fn started_one(&mut self) {
        self.started = self.started.saturating_add(1);
        self.free = self.free.saturating_add(1);
    }

    /// A worker took a task: busy until its result is made.
    pub(crate) fn took(&mut self) {
        self.free = self.free.saturating_sub(1);
    }

    /// A worker made its result: free again, in the hold of the lock that makes the result seen.
    pub(crate) fn made(&mut self) {
        self.free = self.free.saturating_add(1);
    }

    /// A free worker went, the lane closing and no task waiting.
    pub(crate) fn went(&mut self) {
        self.free = self.free.saturating_sub(1);
    }
}
