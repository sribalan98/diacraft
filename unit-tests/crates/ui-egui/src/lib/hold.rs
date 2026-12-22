//! Worker handles for tests: the font workers a test starts are kept so that the test can join them.

use std::cell::RefCell;
use std::thread::JoinHandle;

thread_local! {
    static FONT_WORKERS: RefCell<Vec<JoinHandle<()>>> = const { RefCell::new(Vec::new()) };
}

/// Keeps the worker's handle so that a test can join it.
pub(crate) fn font_worker(worker: JoinHandle<()>) {
    FONT_WORKERS.with(|workers| workers.borrow_mut().push(worker));
}

/// Joins every font worker started on this thread.
pub(crate) fn join_font_workers() -> std::thread::Result<()> {
    let workers: Vec<JoinHandle<()>> = FONT_WORKERS.with(|workers| workers.borrow_mut().drain(..).collect());
    for worker in workers {
        worker.join()?;
    }
    Ok(())
}
