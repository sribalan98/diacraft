//! A connection of a file (`DataConnection`): its `ID`, every other attribute it had, in order, and the nodes inside it, which the model has no field for.

use crate::sheet::raw::{Passthrough, RawAttrs};

/// A connection of a file (`DataConnection`): its `ID`, every other attribute it had, in order, and the nodes inside it, which the model has no field for.
///
/// **It is never logged** (it may hold a password), so [`Debug`](std::fmt::Debug) names none of its attributes' values.
#[derive(Clone, PartialEq, Eq)]
pub struct Connection {
    pub id: u32,
    pub attrs: RawAttrs,
    pub kept: Passthrough,
}

impl std::fmt::Debug for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Connection {{ id: {}, {} attributes }}", self.id, self.attrs.len())
    }
}
