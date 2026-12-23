//! Worker handles as shipped: the fonts worker runs detached.

/// Drops the worker's handle so the thread runs on its own.
pub(crate) fn font_worker(worker: std::thread::JoinHandle<()>) {
    drop(worker);
}
