//! What a session kept of its last reading, and which drawing and revision it is of.

use super::Held;
use diacraft_doc::Document;
use std::sync::{Arc, Weak};

/// What a session kept of its last reading, and which drawing and revision it is of. **The drawing is held weakly**, which keeps any other document out of its place in memory while the reading is
/// kept: an address alone is met again by a later document once the one read is gone (a command that fails lets go of the document it edited and puts the revision back).
#[derive(Debug, Default)]
pub(crate) struct Kept {
    of: Option<(Weak<Document>, u64)>,
    held: Option<Arc<Held>>,
}

impl Kept {
    /// What was kept for `doc` in revision `revision`, if it is that.
    pub(crate) fn get(&self, doc: &Arc<Document>, revision: u64) -> Option<Arc<Held>> {
        let (read, at) = self.of.as_ref()?;
        (*at == revision && std::ptr::eq(read.as_ptr(), Arc::as_ptr(doc))).then(|| self.held.clone()).flatten()
    }

    /// Keeps `held` as the reading of `doc` in revision `revision`.
    pub(crate) fn put(&mut self, doc: &Arc<Document>, revision: u64, held: Arc<Held>) {
        self.of = Some((Arc::downgrade(doc), revision));
        self.held = Some(held);
    }
}
