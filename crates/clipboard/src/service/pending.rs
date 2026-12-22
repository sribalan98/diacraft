//! A request started and not waited for ([`Service::start`](crate::Service::start)), polled for its answer.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::TryRecvError;
use std::sync::{Arc, mpsc};

use web_time::Instant;

use crate::ClipboardError;

/// A request started and not waited for ([`Service::start`](crate::Service::start)), polled for its answer. Dropping it leaves the request to run; [`Pending::cancel`] stops one that
/// has not begun.
pub struct Pending<T> {
    pub(super) answered: mpsc::Receiver<Result<T, ClipboardError>>,
    pub(super) cancelled: Arc<AtomicBool>,
    #[cfg_attr(not(any(test, feature = "test-support")), expect(dead_code, reason = "read by the test-support overdue helper"))]
    pub(crate) deadline: Option<Instant>,
    pub(super) taken: bool,
}

impl<T> Pending<T> {
    /// The answer, once: `None` while the request waits or runs, and after the answer was given. It makes up no timeout of its own: how a request that runs ends is
    /// not known until it does.
    pub fn poll(&mut self) -> Option<Result<T, ClipboardError>> {
        if self.taken {
            return None;
        }
        let answer = match self.answered.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return None,
            // The thread dropped the request without an answer: the client broke while it ran, and was dropped, so nothing of it is claimed later.
            Err(TryRecvError::Disconnected) => Err(ClipboardError::Failed("the clipboard client broke while answering".to_owned())),
        };
        self.taken = true;
        Some(answer)
    }

    /// Gives up a request that has not begun: the client never sees it. One that runs, or has run, goes on.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}
