//! What the tries of one start remember between them: the adapter the last try chose, those a window could not be made on, and those left out.

use std::sync::{Mutex, PoisonError};

use crate::marker::Store;

use super::Key;

/// What the tries of one start remember between them: the adapter the last try chose, those a window could not be made on, and those left out. A later try leaves the failed ones and the
/// left-out ones out. **Left out** are the adapters an earlier start ended while testing ([`marker`](crate::marker), read when the start began), and those whose test did not return in this start
/// ([`Memory::leave_out`], which also puts them in the file for the next start).
#[derive(Debug, Default)]
pub struct Memory {
    state: Mutex<MemoryState>,
    pub(super) store: Store,
}

#[derive(Debug, Default)]
struct MemoryState {
    chosen: Option<Key>,
    failed: Vec<Key>,
    left_out: Vec<Key>,
}

impl Memory {
    /// The memory of a start whose files are in `store` and which begins with `left_out` left out (what [`Store::open`] read).
    pub fn new(store: Store, left_out: Vec<Key>) -> Memory {
        Memory { state: Mutex::new(MemoryState { left_out, ..MemoryState::default() }), store }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, MemoryState> {
        // A thread that panicked while holding it leaves the lists usable: take them back.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The files of earlier starts: where a test's marker is written.
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// The adapters left out: those an earlier start ended while testing, and those whose test did not return in this start.
    pub fn left_out(&self) -> Vec<Key> {
        self.state().left_out.clone()
    }

    /// The adapters every later try of this start leaves out: [`Memory::failed`] and [`Memory::left_out`].
    pub fn excluded(&self) -> Vec<Key> {
        let state = self.state();
        let mut all = state.failed.clone();
        all.extend(state.left_out.iter().filter(|k| !state.failed.contains(k)).cloned());
        all
    }

    /// The test of `key` did not return in time: it is left out of every later try of this start, and of the next starts (the list file of [`marker`](crate::marker)).
    pub fn leave_out(&self, key: &Key) {
        {
            let mut state = self.state();
            if !state.left_out.contains(key) {
                state.left_out.push(key.clone());
            }
        }
        self.store.leave_out(key);
    }

    /// The selector chose `key`: the window is being made on it.
    pub fn chose(&self, key: Key) {
        self.state().chosen = Some(key);
    }

    /// The window could not be made on the adapter just chosen: it is failed from now on. Returns it; `None` when none was chosen (or it was told already).
    pub fn fail_chosen(&self) -> Option<Key> {
        let mut state = self.state();
        let key = state.chosen.take()?;
        if !state.failed.contains(&key) {
            state.failed.push(key.clone());
        }
        Some(key)
    }

    /// The adapters a window could not be made on, in the order they failed.
    pub fn failed(&self) -> Vec<Key> {
        self.state().failed.clone()
    }
}
