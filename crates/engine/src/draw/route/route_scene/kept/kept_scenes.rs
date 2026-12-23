//! The scenes a session keeps: shared with the thread that is editing for the time of an edit.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use diacraft_doc::Document;
use diacraft_route::Work;

use super::{Kept, SYNC_STEPS, lock};

/// About the most bytes the scenes of a session hold in all, by [`Scene::held_bytes`](super::Scene::held_bytes): checked after each use, past it the page used longest ago is let go. A scene at the caps is about
/// 40 MiB (a page of 10,000 shapes and 10,000 connectors, about 10), so two or three big pages are kept and a drawing of many pages keeps the ones in use.
pub(crate) const MAX_KEPT_BYTES: u64 = 64 * 1024 * 1024;

/// The scenes a session keeps: shared with the thread that is editing for the time of an edit.
#[derive(Debug)]
pub(crate) struct KeptScenes(pub(super) Arc<Mutex<Kept>>);

impl KeptScenes {
    /// Scenes that are let go past `cap` bytes.
    pub(crate) fn with_cap(cap: u64) -> KeptScenes {
        KeptScenes(Arc::new(Mutex::new(Kept { scenes: BTreeMap::new(), tick: 0, cap })))
    }

    /// What the scenes are charged, as accounted ([`Scene::held_bytes`](super::Scene::held_bytes)).
    pub(crate) fn held_bytes(&self) -> u64 {
        lock(&self.0).held()
    }

    /// How many scenes are kept.
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the scene's tests"))]
    pub(crate) fn len(&self) -> usize {
        lock(&self.0).scenes.len()
    }

    /// The pages a scene is kept of, in order.
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the scene's tests"))]
    pub(crate) fn pages(&self) -> Vec<u32> {
        lock(&self.0).scenes.keys().copied().collect()
    }

    /// Lets every scene go: the drawing they were made for is replaced.
    pub(crate) fn clear(&self) {
        lock(&self.0).scenes.clear();
    }

    /// Puts every scene right with `doc`, the document the session has now, and reports nothing of what that moved: the edit that used them did not become the drawing, or another
    /// document was put back (an undo, a redo, a command that failed). A scene of the document it has seen costs a compare of pointers.
    pub(crate) fn sync(&self, doc: &Document) {
        let mut kept = lock(&self.0);
        kept.scenes.retain(|page, _| doc.page(*page).is_some());
        for (page, entry) in &mut kept.scenes {
            // What the put right reports is the edit's own business and this is not an edit; work that runs out leaves a scene that is read whole next time.
            let synced = entry.scene.put_right(doc, *page, &mut Work::new(SYNC_STEPS));
            entry.scene.take_pending();
            // A scene put right in part would report, at the next edit, what came before it too: that edit's landings are not told.
            entry.scene.pending_cut = synced.incomplete;
        }
    }
}

impl Default for KeptScenes {
    fn default() -> KeptScenes {
        KeptScenes::with_cap(MAX_KEPT_BYTES)
    }
}
