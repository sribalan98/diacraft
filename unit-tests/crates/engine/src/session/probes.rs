//! What a session holds, read by the tests: the kept readers and routing scenes, the doubt of the model's count, the reads of the snap, the journal and the wizard's Stop.

use super::Session;
use crate::journal::Journal;
use crate::snap::PageReads;

impl Session {
    /// What the session keeps of the readers of the drawing's page for the next edit, as accounted (`calc_index.rs`): `0` for a page with no formula that reads beyond its
    /// sheet. It is in the session's hold on the process's ledger, beside [`Session::published_held`] and not in it.
    pub fn calc_index_held(&self) -> u64 {
        self.calc_index.held_bytes()
    }

    /// What the session keeps of the routing scenes of the pages its edits have routed on, as accounted (`draw/route/route_scene.rs`): `0` until an edit routes. It is in the session's hold on
    /// the process's ledger, beside [`Session::published_held`] and not in it.
    #[cfg(test)]
    pub(crate) fn route_scene_held(&self) -> u64 {
        self.route_scenes.held_bytes()
    }

    /// How many pages the session keeps a routing scene of, for the tests.
    #[cfg(test)]
    pub(crate) fn kept_scenes(&self) -> usize {
        self.route_scenes.len()
    }

    /// Whether [`Session::model_held`] may be more than what is held: an addition that may have been met twice, and not yet counted again. `None` with no document.
    pub fn model_held_drifted(&self) -> Option<bool> {
        let read_let_go = self.state.as_ref().is_some_and(|s| s.read_counted) && self.kept_read().is_none();
        self.state.as_ref().map(|s| s.held.may_be_more() || read_let_go)
    }

    /// The reads this session keeps for the snap, for the tests that look at what they hold.
    pub fn snap_reads(&self) -> &PageReads {
        &self.reads
    }

    /// The journal itself, with what it holds in memory.
    pub fn journal_log(&self) -> &Journal {
        &self.journal
    }

    /// Whether the person asked a running builder to finish with its partial diagram.
    #[cfg(test)]
    pub(crate) fn wizard_stop_requested(&self) -> bool {
        self.wizard_progress.as_ref().is_some_and(|progress| progress.stop_requested())
    }
}
