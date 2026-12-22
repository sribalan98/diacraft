//! Readers of a memory budget for the tests.

use std::sync::Arc;

use super::super::handle::Handle;
use super::{Budget, PROCESS};

impl Budget {
    /// Whether this is the budget of the process.
    #[must_use]
    pub fn is_process(&self) -> bool {
        matches!(&self.0, Handle::Static(ledger) if std::ptr::eq(*ledger, &PROCESS))
    }

    /// Whether `other` is this very budget (a clone of it).
    #[must_use]
    pub fn is_same(&self, other: &Budget) -> bool {
        match (&self.0, &other.0) {
            (Handle::Static(a), Handle::Static(b)) => std::ptr::eq(*a, *b),
            (Handle::Shared(a), Handle::Shared(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}
