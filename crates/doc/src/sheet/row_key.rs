//! The key of a row within its section.

use std::sync::Arc;

/// The key of a row within its section.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RowKey {
    /// The row's `IX`. It is a key, not a position: rows 0 and 1 may be inherited while the
    /// local section holds only row 2.
    Ix(u32),
    /// The row's `N`.
    Name(Arc<str>),
}

impl RowKey {
    /// A key by name.
    pub fn name(name: &str) -> RowKey {
        RowKey::Name(Arc::from(name))
    }
}
