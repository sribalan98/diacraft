//! What the workers and the caller of a parallel run share: the state under its lock, and the two places they wait.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use super::{Failed, Task, Workers};

pub(super) struct State<'scope, T> {
    /// Tasks given and not yet taken by a worker, with the number each was given.
    pub(super) queue: VecDeque<(u64, Task<'scope, T>)>,
    /// Results made and not yet taken by the caller.
    pub(super) done: BTreeMap<u64, Result<T, Failed>>,
    /// The charge of each task given and not yet taken by the caller, in the order given.
    pub(super) charges: VecDeque<usize>,
    /// The number the next task is given, and the number of the next result the caller takes.
    pub(super) given: u64,
    pub(super) taken: u64,
    /// The sum of `charges`.
    pub(super) charged: usize,
    /// Workers started, and workers that hold no task ([`Workers`]).
    pub(super) workers: Workers,
    /// The system would not make another thread.
    pub(super) no_more_threads: bool,
    /// The lane is closed: workers go when the queue is empty.
    pub(super) closing: bool,
}

pub(super) struct Shared<'scope, T> {
    state: Mutex<State<'scope, T>>,
    /// Workers wait here for a task.
    pub(super) work: Condvar,
    /// The caller waits here for a result.
    pub(super) ready: Condvar,
}

impl<'scope, T> Shared<'scope, T> {
    pub(super) fn lock(&self) -> MutexGuard<'_, State<'scope, T>> {
        // A worker never holds the lock while a task runs, so a poisoned lock is one whose holder was stopped between two plain assignments: the state is whole.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<T> Shared<'_, T> {
    pub(super) fn new() -> Self {
        Shared {
            state: Mutex::new(State {
                queue: VecDeque::new(),
                done: BTreeMap::new(),
                charges: VecDeque::new(),
                given: 0,
                taken: 0,
                charged: 0,
                workers: Workers::default(),
                no_more_threads: false,
                closing: false,
            }),
            work: Condvar::new(),
            ready: Condvar::new(),
        }
    }
}
