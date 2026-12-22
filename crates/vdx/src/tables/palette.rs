//! The colours of the file whose numbers the fixed palette names otherwise.

use std::collections::BTreeMap;
use std::sync::Arc;

/// The colours of the file whose numbers the fixed palette names otherwise.
#[derive(Debug, Default)]
pub(crate) struct Palette {
    pub(super) changed: BTreeMap<u32, Arc<str>>,
}

impl Palette {
    /// The colour a cell holding the number `index` takes as its value: only where the file changed an entry below 24.
    pub(crate) fn changed(&self, index: u32) -> Option<&Arc<str>> {
        self.changed.get(&index)
    }
}
