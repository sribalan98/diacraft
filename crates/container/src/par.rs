//! Threads for work that is made in order and used in order: how many a piece of work may use ([`default_threads`]), and a [`Lane`],
//! which runs tasks on workers and gives their results back **in the order the tasks were given**, whatever order they finished in.
//!
//! The design, and who uses a lane for what, is `docs/architecture.md`, "Threads" and "Threads of an open"; [`Lane`] lists what a lane
//! promises, each of which a test reads back, and [`spare`] how many threads fit beside what a piece of work holds.

pub mod spare;

mod closer;
mod lane;
mod shared;
mod starter;
mod workers;

pub use lane::Lane;

use closer::Closer;
use lane::lane_with;
use shared::Shared;
use starter::Starter;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::PoisonError;
pub(crate) use workers::Workers;

/// The most threads a count is held to.
pub const MAX_THREADS: usize = 64;

/// The name of the variable that says how many threads work may use: for tests and measurement, `1` being the single-threaded path.
pub(crate) const THREADS_VARIABLE: &str = "DIACRAFT_THREADS";

/// A task of a lane that did not give a result: it panicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed;

/// A task of [`run_ordered`]: the closure, and the bytes it holds while it runs.
pub struct Ordered<'env, T> {
    pub charge: usize,
    pub task: Box<dyn FnOnce() -> T + Send + 'env>,
}

type Task<'scope, T> = Box<dyn FnOnce() -> T + Send + 'scope>;

/// How many threads a piece of work may use when its caller has no count of its own: **`DIACRAFT_THREADS`** when it holds a whole number (held to 1 to [`MAX_THREADS`]), else the
/// cores the machine has less one (a core is left to the window), and at least one. On the web it is always 1.
pub fn default_threads() -> usize {
    if cfg!(target_arch = "wasm32") {
        return 1;
    }
    from_setting(std::env::var(THREADS_VARIABLE).ok().as_deref(), std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get))
}

/// The count that a setting of `THREADS_VARIABLE` and `cores` give: the setting when it is a whole number, held to 1 to [`MAX_THREADS`], else the cores less one. The renderer's count of
/// the threads of a frame is this one (`diacraft_render::default_threads`), as a save's and an open's are.
pub fn from_setting(setting: Option<&str>, cores: usize) -> usize {
    match setting.and_then(|text| text.trim().parse::<usize>().ok()) {
        Some(n) => n.clamp(1, MAX_THREADS),
        None => cores.saturating_sub(1).clamp(1, MAX_THREADS),
    }
}

/// The address-space limit of this process, in bytes: `None` when it has none, which is when a thread costs no more than its stack, or when the system does not say (only Linux does, in `/proc/self/limits`, and
/// only there is the arena of a thread a reserve of address space). Read once for a process (a frame asks for it every time it is drawn), as the renderer read it.
pub(crate) fn address_space_limit() -> Option<u64> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    static LIMIT: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *LIMIT.get_or_init(|| std::fs::read_to_string("/proc/self/limits").ok().and_then(|text| limit_in(&text)))
}

/// The soft limit of address space that the text of `/proc/self/limits` says, in bytes: `None` for `unlimited`.
fn limit_in(limits: &str) -> Option<u64> {
    let line = limits.lines().find(|line| line.starts_with("Max address space"))?;
    let soft = line.trim_start_matches("Max address space").split_whitespace().next()?;
    soft.parse::<u64>().ok()
}

/// Runs `body` with a lane of at most `workers` threads. The threads are joined before this returns: a task that was given and not taken is run to its end, or dropped unrun when
/// it was still waiting for a worker and `body` is done (the caller took the results it wanted, or failed).
pub fn lane<'env, T, R>(workers: usize, body: impl for<'scope> FnOnce(&Lane<'scope, 'env, T>) -> R) -> R
where
    T: Send + 'env,
{
    lane_with(workers, Starter::default(), body)
}

fn run<T>(task: Task<'_, T>) -> Result<T, Failed> {
    // A task owns what it works on and leaves nothing half made behind it when it panics: the lane reports it and goes on.
    catch_unwind(AssertUnwindSafe(task)).map_err(|_| Failed)
}

/// The loop of a worker, which was counted free when it was started.
fn work<T>(shared: &Shared<'_, T>) {
    let mut state = shared.lock();
    loop {
        if let Some((number, task)) = state.queue.pop_front() {
            // Busy from here until its result is made.
            state.workers.took();
            drop(state);
            let result = run(task);
            state = shared.lock();
            state.done.insert(number, result);
            // Free again in the hold of the lock that makes the result seen: a caller that takes it and gives another task finds this worker free, and starts no other for it.
            // The lock is held on to the next task or to the wait, so the worker is never between the two unseen.
            state.workers.made();
            shared.ready.notify_all();
        } else if state.closing {
            state.workers.went();
            return;
        } else {
            state = shared.work.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Runs `tasks` on at most `workers` threads and gives their results **in the order of the tasks**, whatever order they finished in; a task that panicked is [`Failed`] in its place.
/// The charges of the tasks in flight are held to `window` (a task charged more than `window` runs when no other is in flight), as the caller of a [`Lane`] does by hand.
pub fn run_ordered<'env, T: Send + 'env>(workers: usize, window: usize, tasks: Vec<Ordered<'env, T>>) -> Vec<Result<T, Failed>> {
    let count = tasks.len();
    lane(workers, |lane: &Lane<'_, '_, T>| {
        let mut out: Vec<Result<T, Failed>> = Vec::new();
        // A list that cannot be had is the caller's out of memory: the results that do not fit are not kept, and the count says so.
        if out.try_reserve_exact(count).is_err() {
            return out;
        }
        for Ordered { charge, task } in tasks {
            while lane.pending() > 0 && lane.charged().saturating_add(charge) > window {
                out.extend(lane.take());
            }
            lane.submit(charge, task);
        }
        while let Some(result) = lane.take() {
            out.push(result);
        }
        out
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/container/src/par/tests.rs"]
mod tests;
