//! What a thread-local held before a value was entered into it, put back when the guard is dropped, also while a panic unwinds.

use std::cell::RefCell;
use std::thread::LocalKey;

/// For as long as it lives, the thread-local it was made for holds the value that was entered; dropping it puts back what that held before. One inside another puts back the
/// outer one's value.
#[derive(Debug)]
pub(crate) struct Replaced<T: 'static> {
    slot: &'static LocalKey<RefCell<Option<T>>>,
    previous: Option<T>,
}

impl<T> Replaced<T> {
    /// Puts `value` into `slot` and keeps what was there.
    pub(crate) fn enter(slot: &'static LocalKey<RefCell<Option<T>>>, value: Option<T>) -> Replaced<T> {
        Replaced { slot, previous: slot.with(|current| current.replace(value)) }
    }
}

impl<T> Drop for Replaced<T> {
    fn drop(&mut self) {
        let previous = self.previous.take();
        self.slot.with(|current| *current.borrow_mut() = previous);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/threads/replaced/tests.rs"]
mod tests;
