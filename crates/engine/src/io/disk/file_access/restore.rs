//! Puts the scope it replaced back when dropped, also when the work panics.

use super::{SCOPE, Scope};

/// Puts the scope it replaced back when dropped, also when the work panics.
pub(super) struct Restore(pub(super) Option<Scope>);

impl Drop for Restore {
    fn drop(&mut self) {
        let previous = self.0.take();
        SCOPE.with(|s| *s.borrow_mut() = previous);
    }
}
