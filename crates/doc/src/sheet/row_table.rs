//! The lookup table behind a [`Rows`](crate::sheet::Rows): shared by its clones, and compared as always equal (two lists are equal by their rows).

use super::Table;
use std::sync::{Arc, Mutex, PoisonError};

/// The lookup table behind a [`Rows`](crate::sheet::Rows): shared by its clones, and compared as always equal (two lists are equal by their rows).
#[derive(Debug, Default)]
pub(super) struct RowTable(pub(super) Mutex<Option<Arc<Table>>>);

impl Clone for RowTable {
    fn clone(&self) -> RowTable {
        RowTable(Mutex::new(self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()))
    }
}
