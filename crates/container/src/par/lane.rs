//! Runs the tasks given to it on worker threads and gives their results back in order.

use std::sync::{Arc, PoisonError};
use std::thread::{Builder, Scope};

use super::{Closer, Failed, MAX_THREADS, Shared, Starter, run, work};

/// Runs the tasks given to it on worker threads and gives their results back in order; made by [`lane`](crate::par::lane). **What a lane promises**,
/// each of which a test reads back:
///
/// * **The results come in the order of the tasks**, so a caller that writes each result as it comes writes the same bytes at one worker as at thirty:
///   the work of a task runs anywhere, and its place in the output is fixed by its place in the order.
/// * **A task that panics is an error and not a panic** ([`Failed`]): the worker catches it, the lane goes on, and the caller says in its own words what
///   failed. A panic that crosses a joined thread is not an error a caller can handle, and the web build aborts on any panic, so nothing here relies on one.
/// * **The caller keeps the budget**: a task is given a *charge* (the bytes it holds while it is pending), the lane adds the charges of the tasks not yet
///   taken ([`Lane::charged`]), and the caller, which knows its own budget, takes results (which gives their charge back) before it gives more work. The
///   lane never waits for a charge itself, so no budget can make it wait on itself.
/// * **No thread is made that is not needed**: a worker is started when a task is given and more tasks wait than there are workers free to take them
///   (never more than the count asked for). A worker is free from when it is started until it takes a task, and again in the hold of the lock that makes
///   its result seen, so **the workers are never more than the most tasks that were in flight at once**, whatever order the system runs the threads in.
///   So a save of three parts makes three threads, not thirty-one: each thread costs its stack and its allocator's arena, address space that a process
///   under a limit does not have to spare. A thread that the system will not make is not an error: the task runs where it was given, on the caller's thread.
/// * **On the web nothing is spawned** (`target_arch = "wasm32"`): every task runs where it was given. So does a lane of no workers, the single-threaded path.
pub struct Lane<'scope, 'env, T> {
    shared: Arc<Shared<'scope, T>>,
    /// The scope the workers are started in, or none for a lane that runs its tasks where they are given.
    scope: Option<&'scope Scope<'scope, 'env>>,
    max_workers: usize,
    starter: Starter,
}

impl<'scope, T: Send + 'scope> Lane<'scope, '_, T> {
    /// Gives a task, which holds `charge` bytes while it is pending. It runs on a worker, started if the tasks waiting are more than the workers free to take them and the count
    /// allows, or on this thread when no worker can be had.
    pub fn submit(&self, charge: usize, task: impl FnOnce() -> T + Send + 'scope) {
        let mut state = self.shared.lock();
        let number = state.given;
        state.given += 1;
        state.charges.push_back(charge);
        state.charged = state.charged.saturating_add(charge);
        state.queue.push_back((number, Box::new(task)));
        if let Some(scope) = self.scope
            && state.workers.wants_one(state.queue.len(), self.max_workers)
            && !state.no_more_threads
        {
            let shared = Arc::clone(&self.shared);
            let starter = self.starter.clone();
            let place = state.workers.started;
            match Builder::new().name("diacraft-lane".to_owned()).spawn_scoped(scope, move || {
                starter.start(place);
                work(&shared);
            }) {
                // Free until it takes a task, which it looks for when it starts: a task given before then is its to take, and needs no other worker.
                Ok(_) => state.workers.started_one(),
                Err(_) => state.no_more_threads = true,
            }
        }
        if state.workers.started == 0 {
            // No worker, and none can be had: the task runs here, now (the first in the queue, which this task is, being alone in it).
            if let Some((number, task)) = state.queue.pop_front() {
                drop(state);
                let result = run(task);
                self.shared.lock().done.insert(number, result);
            }
            return;
        }
        drop(state);
        self.shared.work.notify_one();
    }

    /// Gives a result that is made already, to be taken in its place in the order (a task that is no work, or work the caller has done itself).
    pub fn submit_done(&self, charge: usize, result: T) {
        let mut state = self.shared.lock();
        let number = state.given;
        state.given += 1;
        state.charges.push_back(charge);
        state.charged = state.charged.saturating_add(charge);
        state.done.insert(number, Ok(result));
    }

    /// How many tasks were given and not taken.
    pub fn pending(&self) -> usize {
        let state = self.shared.lock();
        usize::try_from(state.given - state.taken).unwrap_or(usize::MAX)
    }

    /// The sum of the charges of the tasks given and not taken.
    pub fn charged(&self) -> usize {
        self.shared.lock().charged
    }

    /// The result of the oldest task not taken **when it is made**, and `None` when it is not or when every task given has been taken (it never waits).
    pub fn try_take(&self) -> Option<Result<T, Failed>> {
        let mut state = self.shared.lock();
        let number = state.taken;
        let result = state.done.remove(&number)?;
        state.taken += 1;
        let charge = state.charges.pop_front().unwrap_or(0);
        state.charged = state.charged.saturating_sub(charge);
        Some(result)
    }

    /// The result of the oldest task not taken, waiting for it: `None` when every task given has been taken. The charge of the task is given back.
    pub fn take(&self) -> Option<Result<T, Failed>> {
        let mut state = self.shared.lock();
        if state.taken == state.given {
            return None;
        }
        loop {
            let number = state.taken;
            if let Some(result) = state.done.remove(&number) {
                state.taken += 1;
                let charge = state.charges.pop_front().unwrap_or(0);
                state.charged = state.charged.saturating_sub(charge);
                return Some(result);
            }
            state = self.shared.ready.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// [`lane`], with what each worker does as it starts.
pub(super) fn lane_with<'env, T, R>(workers: usize, starter: Starter, body: impl for<'scope> FnOnce(&Lane<'scope, 'env, T>) -> R) -> R
where
    T: Send + 'env,
{
    let workers = if cfg!(target_arch = "wasm32") { 0 } else { workers.min(MAX_THREADS) };
    if workers == 0 {
        return body(&Lane { shared: Arc::new(Shared::new()), scope: None, max_workers: 0, starter });
    }
    std::thread::scope(|scope| {
        let lane = Lane { shared: Arc::new(Shared::new()), scope: Some(scope), max_workers: workers, starter };
        // Whatever ends `body` (it returns, or it unwinds), the workers are told to go, so that the scope can join them.
        let _closer = Closer(Arc::clone(&lane.shared));
        body(&lane)
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/par/lane/probes.rs"]
mod probes;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/par/lane/tests.rs"]
mod tests;
