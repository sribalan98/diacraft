//! The caller's side of a queued request.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use super::QUEUED;

const GIVEN_UP: u8 = 2;

/// The caller's side of a queued request.
pub struct Ticket(pub(super) Arc<AtomicU8>);

impl Ticket {
    /// Stops waiting for the request. `true`: the window had not taken it, so it never runs, and the caller
    /// can say "timeout, it will not run" and retry without the work being done twice. `false`: the window
    /// has taken it (or has finished it); what came of it is not known to the caller.
    pub fn give_up(&self) -> bool {
        self.0.compare_exchange(QUEUED, GIVEN_UP, Ordering::SeqCst, Ordering::SeqCst).is_ok()
    }
}
