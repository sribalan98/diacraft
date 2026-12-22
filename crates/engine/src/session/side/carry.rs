//! The stencils open for editing go over to the session that replaces theirs: an Open in a window reads the drawing into a session of its own, where `file.open` keeps them in the session
//! it runs in.

use super::{Caches, DocId, DocKind, Side, Slot};
use crate::Session;
use crate::error::{Result, failed};

/// The command whose doing this is, for a refusal.
const CMD: &str = "file.open";

impl Session {
    /// Takes the stencils `from` has open for editing into this session, as `file.open` keeps them: with their unsaved changes, their undo histories and the master windows of their
    /// masters. The drawing and the master windows of the drawing stay in `from`. A window that reads a drawing into a session of its own calls it before it lets the old session go.
    /// From then on this session gives no stencil id, master window number or title of a new stencil that `from` has given.
    pub fn carry_editable_stencils(&mut self, from: &mut Session) -> Result<()> {
        self.stencils_mut().count_on_from(from.stencils());
        self.side.master_count = self.side.master_count.max(from.side.master_count);
        let ids: Vec<String> = from.editable_stencils().map(|stencil| stencil.id.to_owned()).collect();
        if ids.is_empty() {
            return Ok(());
        }
        if self.state.is_none() {
            return Err(failed(CMD, "no document open"));
        }
        // With the drawing in front every side document is parked, with its state in its slot.
        from.switch_to(CMD, &DocId::Drawing)?;
        for id in &ids {
            self.stencils_mut().carry(from.stencils(), id);
        }
        // The caches that are made here hold on this session's budget.
        let _budget = self.budget.enter();
        self.side.take_stencils_of(&mut from.side);
        from.publish_held();
        self.publish_held();
        Ok(())
    }
}

impl Side {
    /// Moves the stencils of `from`, with the master windows of their masters, into this one, parked and with empty caches. The drawing and its master windows stay in `from`, whose
    /// drawing is the active document.
    fn take_stencils_of(&mut self, from: &mut Side) {
        let (moved, kept): (Vec<Slot>, Vec<Slot>) = std::mem::take(&mut from.slots).into_iter().partition(|slot| match slot.id.kind() {
            DocKind::Drawing => false,
            DocKind::Stencil => true,
            DocKind::Master => matches!(slot.info.owner, Some(DocId::Stencil(_))),
        });
        // A session with no side document holds no slot, the drawing's neither.
        if kept.len() > 1 {
            from.slots = kept;
        }
        for Slot { id, info, state, .. } in moved {
            if let Some(state) = state {
                self.insert(id, info, state, Caches::fresh());
            }
        }
    }
}
