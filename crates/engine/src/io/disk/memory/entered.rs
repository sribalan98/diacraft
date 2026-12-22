//! Keeps a [`Budget`] current in this thread ([`Budget::enter`]), and puts the one that was current back when it is dropped.

use super::{Budget, CURRENT};
use std::marker::PhantomData;

/// Keeps a [`Budget`] current in this thread ([`Budget::enter`]), and puts the one that was current back when it is dropped. It stays in the thread that made it.
#[derive(Debug)]
pub struct Entered {
    pub(super) before: Option<Budget>,
    /// Not `Send`: the current budget is the thread's.
    pub(super) thread: PhantomData<*const ()>,
}

impl Drop for Entered {
    fn drop(&mut self) {
        let before = self.before.take();
        // A thread that is ending has no slot left to put back into.
        let _ = CURRENT.try_with(|current| current.replace(before));
    }
}
