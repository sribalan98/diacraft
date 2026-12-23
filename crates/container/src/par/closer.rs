//! Closes the lane when it is dropped: the tasks still waiting for a worker are dropped, and the workers go.

use std::sync::Arc;

use super::Shared;

/// Closes the lane when it is dropped: the tasks still waiting for a worker are dropped, and the workers go.
pub(super) struct Closer<'scope, T>(pub(super) Arc<Shared<'scope, T>>);

impl<T> Drop for Closer<'_, T> {
    fn drop(&mut self) {
        let mut state = self.0.lock();
        state.closing = true;
        state.queue.clear();
        drop(state);
        self.0.work.notify_all();
    }
}
