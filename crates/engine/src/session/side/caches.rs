//! What a document that is not active keeps besides its state.

use crate::calc_index::KeptIndex;
use crate::draw::page_index::KeptPageIndex;
use crate::draw::route_scene::KeptScenes;

/// What a document that is not active keeps besides its state.
pub(super) struct Caches {
    pub(super) calc_index: KeptIndex,
    pub(super) route_scenes: KeptScenes,
    pub(super) page_index: KeptPageIndex,
}

impl Caches {
    /// Empty caches. The page index holds on the budget that is current, so a session makes them under its own.
    pub(super) fn fresh() -> Caches {
        Caches { calc_index: KeptIndex::default(), route_scenes: KeptScenes::default(), page_index: KeptPageIndex::default() }
    }

    /// What the session's hold on the process's ledger counts of them: the readers of the cells and the routing scenes.
    pub(super) fn held_bytes(&self) -> u64 {
        self.calc_index.held_bytes().saturating_add(self.route_scenes.held_bytes())
    }
}
