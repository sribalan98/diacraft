//! Work on a thread of its own, waited for at most a set time.

use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use diacraft_engine::guard;

/// The stack of the thread a test runs on: the main thread's (`.cargo/config.toml` gives Windows 8 MiB), which is what the test had before it had a thread of its own. Drivers load libraries and
/// enumerate devices in the first calls, and some use a lot of stack. The memory is reserved, not used.
const TEST_STACK_BYTES: usize = 8 * 1024 * 1024;

/// How work run by [`run_within`] ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Ran<T> {
    /// It returned this in time.
    Done(T),
    /// It panicked, or its thread could not be made: the words.
    Failed(String),
    /// It was still running when the time was up. Its thread is left behind.
    TimedOut,
}

/// Runs `work` on a thread of its own and waits for it at most `limit`, so that a driver call that blocks cannot keep the start waiting for ever. A panic of `work` is caught on its
/// thread. A thread that is still running at the end of `limit` is left behind: it ends with the process, or whenever its call returns, and its answer is dropped. `wait` does the
/// waiting: `Receiver::recv_timeout`, or in a test one that stands for a clock that has reached the limit.
pub fn run_within<T: Send + 'static>(
    limit: Duration,
    wait: impl FnOnce(&Receiver<Result<T, String>>, Duration) -> Result<Result<T, String>, RecvTimeoutError>,
    work: impl FnOnce() -> T + Send + 'static,
) -> Ran<T> {
    wait_for(start_work(work), limit, wait)
}

/// The worker sends either its answer or the panic caught on its thread.
pub(super) fn start_work<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> std::io::Result<Receiver<Result<T, String>>> {
    let (sender, receiver) = channel();
    std::thread::Builder::new().name("graphics test".to_owned()).stack_size(TEST_STACK_BYTES).spawn(move || {
        // The receiver is gone when the start gave up on this work: nobody is left to tell.
        let _ = sender.send(guard::catch_panic(work));
    })?;
    Ok(receiver)
}

/// What the answer of the thread [`start_work`] started came to, after `wait` has waited for it at most `limit`.
pub(super) fn wait_for<T>(
    started: std::io::Result<Receiver<Result<T, String>>>,
    limit: Duration,
    wait: impl FnOnce(&Receiver<Result<T, String>>, Duration) -> Result<Result<T, String>, RecvTimeoutError>,
) -> Ran<T> {
    let receiver = match started {
        Ok(receiver) => receiver,
        Err(e) => return Ran::Failed(format!("the test could not start a thread: {e}")),
    };
    match wait(&receiver, limit) {
        Ok(Ok(done)) => Ran::Done(done),
        Ok(Err(panicked)) => Ran::Failed(format!("the test panicked: {panicked}")),
        Err(RecvTimeoutError::Timeout) => Ran::TimedOut,
        Err(RecvTimeoutError::Disconnected) => Ran::Failed("the test's thread ended with no answer".to_owned()),
    }
}
