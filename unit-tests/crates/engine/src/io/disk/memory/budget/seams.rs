//! Seams that make a budget of a test's own.

use std::sync::Arc;

use super::super::handle::Handle;
use super::super::{Budget, Ledger};

impl Budget {
    /// A budget of its own, with nothing held: what its holders hold, and the reads they run, are not counted in the process's, and the process's are not counted in it. Test support
    /// (the `test-support` feature): the running program has one budget, the process's.
    #[must_use]
    pub fn private() -> Budget {
        Budget(Handle::Shared(Arc::new(Ledger::new())))
    }
}
