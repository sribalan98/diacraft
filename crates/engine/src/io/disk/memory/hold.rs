//! Bytes held for a read to leave room for, for as long as the `Hold` lives.

use super::handle::Handle;
use super::{Kind, current, locked};
use std::sync::Mutex;

/// Bytes held for a read to leave room for, for as long as the `Hold` lives. See the module.
///
/// **One hold changes by one thread at a time** ([`Hold::set`]): its figure and the total move together. (A hold that was changed from two threads took its new figure and then moved the total by
/// the difference, and a thread that took before the other had added was cut at nothing: what the other added was left in the total for good.)
#[derive(Debug)]
pub struct Hold {
    pub(super) ledger: Handle,
    pub(super) kind: Kind,
    /// What this hold has put in the ledger; the lock is held while the ledger is changed by the difference.
    pub(super) bytes: Mutex<u64>,
}

impl Hold {
    /// A hold of `bytes`: the total of the current budget ([`current`]: the process's, or that of the session whose command is running) is `bytes` more until it is dropped.
    #[must_use]
    pub fn new(bytes: u64) -> Hold {
        current().hold(bytes)
    }

    pub(super) fn on(ledger: impl Into<Handle>, bytes: u64) -> Hold {
        let ledger = ledger.into();
        ledger.add(bytes);
        Hold { ledger, kind: Kind::Held, bytes: Mutex::new(bytes) }
    }

    /// What this hold holds.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        *locked(&self.bytes)
    }

    /// Makes this hold `bytes`: the total of the budget it is on moves by the difference.
    pub fn set(&self, bytes: u64) {
        let mut own = locked(&self.bytes);
        let before = std::mem::replace(&mut *own, bytes);
        if bytes >= before {
            self.ledger.add(bytes - before);
        } else {
            self.ledger.take(self.kind, before - bytes);
        }
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let own = match self.bytes.get_mut() {
            Ok(bytes) => std::mem::take(bytes),
            Err(poisoned) => std::mem::take(poisoned.into_inner()),
        };
        self.ledger.take(self.kind, own);
    }
}
