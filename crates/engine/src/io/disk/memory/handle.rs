//! The ledger a [`Hold`](super::hold::Hold), a [`Reservation`](super::reservation::Reservation) or a [`Budget`](super::budget::Budget) is on: the process's, which lives for the whole run, or a private one that its holders share.

use super::Ledger;
use std::ops::Deref;
use std::sync::Arc;

/// The ledger a [`Hold`](super::hold::Hold), a [`Reservation`](super::reservation::Reservation) or a [`Budget`](super::budget::Budget) is on: the process's, which lives for the whole run, or a private one that its holders share.
#[derive(Clone, Debug)]
pub(super) enum Handle {
    /// The process's ledger, or a `static` ledger of a unit test.
    Static(&'static Ledger),
    /// A ledger of its own (`Budget::private`), kept alive by every hold, reservation and session that is on it. Only a test makes one.
    #[cfg_attr(not(any(test, feature = "test-support")), expect(dead_code, reason = "a shared ledger exists only for test support"))]
    Shared(Arc<Ledger>),
}

impl Deref for Handle {
    type Target = Ledger;

    fn deref(&self) -> &Ledger {
        match self {
            Handle::Static(ledger) => ledger,
            Handle::Shared(ledger) => ledger,
        }
    }
}

impl From<&'static Ledger> for Handle {
    fn from(ledger: &'static Ledger) -> Handle {
        Handle::Static(ledger)
    }
}
