//! Builders for the reservation's tests.

use std::time::Duration;

use super::super::Reservation;
use super::super::handle::Handle;

impl Reservation {
    /// A reservation that does not wait, on a ledger of a test's own.
    pub(in crate::io::disk::memory) fn on(ledger: impl Into<Handle>, budget: u64) -> Reservation {
        Reservation::waiting(ledger, budget, Duration::ZERO)
    }
}
