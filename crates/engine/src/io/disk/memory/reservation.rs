//! What a read that is running has reserved of the budget: all that was left of it when the read began, held until the reservation is dropped.

use super::handle::Handle;
use super::{Hold, Kind, Taken, turn};
use std::sync::Mutex;
use std::time::Duration;

/// The room a read that must not wait is given beside a read that holds the budget ([`reserve_read_brief`](crate::io::disk::memory::reserve_read_brief)): what the reader keeps back from its pool for a list that grows
/// ([`diacraft_vsdx::cost::GROWTH_BYTES`], 64 MiB) and 128 MiB for the file, the package and the model.
pub const SLICE_BYTES: u64 = diacraft_vsdx::cost::GROWTH_BYTES + (128 << 20);

/// What a read that is running has reserved of the budget: all that was left of it when the read began, held until the reservation is dropped. See the module.
#[derive(Debug)]
pub struct Reservation {
    pub(super) hold: Hold,
    /// What the process held and had reserved when the reservation was made (the reservations of other reads included), before this one.
    pub(super) beside: u64,
    /// The part of that which reads that were running had reserved.
    pub(super) beside_reads: u64,
}

impl Reservation {
    fn taken(ledger: Handle, taken: Taken) -> Reservation {
        // The room is held here, so no reader slips in between the two.
        if taken.kind == Kind::Reserved && taken.bytes > 0 {
            turn::took_the_budget(&ledger);
        }
        Reservation { hold: Hold { ledger, kind: taken.kind, bytes: Mutex::new(taken.bytes) }, beside: taken.beside, beside_reads: taken.reads }
    }

    pub(super) fn waiting(ledger: impl Into<Handle>, budget: u64, wait: Duration) -> Reservation {
        let ledger = ledger.into();
        let taken = ledger.reserve(budget, wait, 0);
        Reservation::taken(ledger, taken)
    }

    pub(super) fn brief(ledger: impl Into<Handle>, budget: u64) -> Reservation {
        let ledger = ledger.into();
        let taken = ledger.reserve(budget, Duration::ZERO, SLICE_BYTES);
        Reservation::taken(ledger, taken)
    }

    /// What was reserved: the memory the read may use, the file it holds included.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.hold.bytes()
    }

    /// What the process held, beside this reservation, when it was made.
    #[must_use]
    pub fn beside(&self) -> u64 {
        self.beside
    }

    /// The part of [`Reservation::beside`] that reads which were running had reserved: a refusal says that a file is being read, and to wait for it.
    #[must_use]
    pub fn beside_reads(&self) -> u64 {
        self.beside_reads
    }

    /// The limits of the read: the reader's own, with the memory it may use what was reserved.
    #[must_use]
    pub fn limits(&self) -> diacraft_vsdx::Limits {
        diacraft_vsdx::Limits { max_memory: self.bytes(), ..diacraft_vsdx::Limits::default() }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/memory/reservation/fixtures.rs"]
mod fixtures;
