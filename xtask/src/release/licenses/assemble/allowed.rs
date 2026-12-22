//! What `deny.toml` allows: the licences of everything, and more for a named crate.

use std::collections::{BTreeMap, BTreeSet};

/// What `deny.toml` allows: the licences of everything, and more for a named crate.
#[derive(Debug, Clone, Default)]
pub struct Allowed {
    pub global: BTreeSet<String>,
    pub per_crate: BTreeMap<String, BTreeSet<String>>,
}

impl Allowed {
    /// Whether `krate` may be used under `id`.
    pub fn permits(&self, krate: &str, id: &str) -> bool {
        self.global.contains(id) || self.per_crate.get(krate).is_some_and(|set| set.contains(id))
    }
}
