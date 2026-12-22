//! The thread's client, and the failure to open one.

use std::panic::{AssertUnwindSafe, catch_unwind};

use std::sync::atomic::Ordering;
use std::time::Duration;

use web_time::Instant;

use crate::{Backend, ClipboardError};

use super::{Clock, Job, Opener, Shared};

/// How long the client's close may take on the thread: less than [`CLOSE_WAIT`](crate::CLOSE_WAIT), so that a drop sees it end.
const CLOSE_BUDGET: Duration = Duration::from_millis(800);

/// The least time between two tries to open a client.
const RETRY: Duration = Duration::from_secs(1);

/// The longest a client serves before the thread looks for a request again, whether or not its waker was called.
const SERVE_SLICE: Duration = Duration::from_millis(500);

/// The thread's client, and the failure to open one.
pub(super) struct Link {
    pub(super) open: Opener,
    clock: Clock,
    client: Option<Box<dyn Backend>>,
    /// When the last try to open failed, and why.
    failed: Option<(Instant, ClipboardError)>,
    /// Whether the last outage was logged.
    logged: bool,
}

impl Link {
    pub(super) fn new(open: Opener, clock: Clock) -> Link {
        Link { open, clock, client: None, failed: None, logged: false }
    }

    pub(super) fn serving(&self) -> bool {
        self.client.as_ref().is_some_and(|client| client.needs_serving())
    }

    /// Drops the client, which the next request opens again.
    fn drop_client(&mut self, shared: &Shared) {
        shared.set_waker(None);
        let old = self.client.take();
        // A broken client may break again while it is dropped.
        let _ = catch_unwind(AssertUnwindSafe(move || drop(old)));
    }

    /// The client, opened if there is none and the last failure is old enough.
    fn client(&mut self, shared: &Shared) -> Result<&mut dyn Backend, ClipboardError> {
        if self.client.is_none() {
            let now = (self.clock)();
            if let Some((at, why)) = &self.failed
                && now.saturating_duration_since(*at) < RETRY
            {
                return Err(why.clone());
            }
            let open = &mut self.open;
            let opened =
                catch_unwind(AssertUnwindSafe(open)).unwrap_or_else(|_| Err(ClipboardError::Failed("opening the clipboard broke".to_owned())));
            match opened {
                Ok(client) => {
                    if std::mem::take(&mut self.logged) {
                        log::info!("the system clipboard is available again: {}", client.capabilities().name);
                    } else {
                        log::debug!("system clipboard: {}", client.capabilities().name);
                    }
                    shared.set_waker(client.waker());
                    self.failed = None;
                    self.client = Some(client);
                }
                Err(why) => {
                    if !std::mem::replace(&mut self.logged, true) {
                        log::warn!("the system clipboard is unavailable: {why}");
                    }
                    self.failed = Some(((self.clock)(), why.clone()));
                    return Err(why);
                }
            }
        }
        match self.client.as_mut() {
            Some(client) => Ok(client.as_mut()),
            None => Err(ClipboardError::Failed("no clipboard client".to_owned())),
        }
    }

    pub(super) fn run(&mut self, job: Job, shared: &Shared) {
        let Job { number, run } = job;
        let broke = catch_unwind(AssertUnwindSafe(|| run(self.client(shared)))).is_err();
        if broke {
            log::error!("the system clipboard client broke");
            self.drop_client(shared);
        }
        shared.done.store(number, Ordering::SeqCst);
    }

    pub(super) fn serve(&mut self, shared: &Shared) {
        let Some(client) = self.client.as_mut() else { return };
        let until = Instant::now() + SERVE_SLICE;
        let served = catch_unwind(AssertUnwindSafe(|| client.serve(until)));
        match served {
            Ok(Ok(())) => {}
            Ok(Err(why)) => {
                log::warn!("the system clipboard stopped serving: {why}");
                self.drop_client(shared);
            }
            Err(_) => {
                log::error!("the system clipboard client broke while serving");
                self.drop_client(shared);
            }
        }
    }

    pub(super) fn close(&mut self, shared: &Shared) {
        shared.set_waker(None);
        let Some(client) = self.client.as_mut() else { return };
        let deadline = Instant::now() + CLOSE_BUDGET;
        let closed = catch_unwind(AssertUnwindSafe(|| client.close(deadline)));
        if let Ok(Err(why)) = closed {
            log::warn!("the clipboard was not handed over: {why}");
        }
    }
}
