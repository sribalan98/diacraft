//! The answer the engine gave for one drawing, revision, page, selection and minimum distance.

use std::cell::RefCell;
use std::sync::Arc;

use super::Facts;

/// What was read: for which key and shapes, and what the engine said.
struct Held {
    key: Key,
    ids: Vec<u32>,
    facts: Arc<Facts>,
}

/// The answer the engine gave for one drawing, revision, page, selection and minimum distance.
pub(crate) struct PointsView {
    held: RefCell<Option<Held>>,
    /// What a selection past the window's caps is told as: never read, so one answer serves them all.
    pub(super) unread: Arc<Facts>,
}

/// What a read of the shapes selected is for: the drawing's generation, its revision, the page and the minimum distance (as its bits); the shapes are kept beside it.
type Key = (u64, u64, u32, u64);

impl PointsView {
    /// The facts kept for `key` and the shapes `ids`, or what `read` says (once: it is kept). **A frame that finds them kept copies nothing**: the shapes are compared in place.
    pub(super) fn facts(&self, key: Key, ids: &[u32], read: impl FnOnce() -> Facts) -> Arc<Facts> {
        if let Ok(held) = self.held.try_borrow()
            && let Some(kept) = held.as_ref()
            && kept.key == key
            && kept.ids == ids
        {
            return Arc::clone(&kept.facts);
        }
        let facts = Arc::new(read());
        if let Ok(mut held) = self.held.try_borrow_mut() {
            *held = Some(Held { key, ids: ids.to_vec(), facts: Arc::clone(&facts) });
        }
        facts
    }
}

impl Default for PointsView {
    fn default() -> Self {
        PointsView { held: RefCell::new(None), unread: Arc::new(Facts::Unread) }
    }
}
