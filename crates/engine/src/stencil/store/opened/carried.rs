//! Stencil files that go from one session to another: one is shared and not read again, and one that is open for editing is carried over to the session that replaces its own.

use std::sync::Arc;

use super::{OpenedStencil, OpenedStencils};

impl OpenedStencils {
    /// Takes the stencil **file** `id` (`file-1`, ...) as `other` has it open, **the same model, shared and not read again**, under the id `other` gives it. A stencil of that id
    /// that is open here already is left as it is. → whether what is open here is what `other` has open: `false` where `other` has no stencil file of that id, this session holds another
    /// read under it, or no more stencils fit. The built-in stencils are not touched, and the ids this session gives later come after the one it took.
    pub(crate) fn share_file(&mut self, other: &OpenedStencils, id: &str) -> bool {
        let Some(theirs) = other.get(id).filter(|s| s.bundled.is_none()) else { return false };
        self.take_file(theirs)
    }

    /// [`OpenedStencils::share_file`] for a stencil file that is held by the caller: a session that is made for a drawing read from a file takes the stencils the window had open.
    pub(crate) fn take_file(&mut self, theirs: &Arc<OpenedStencil>) -> bool {
        if theirs.bundled.is_some() {
            return false;
        }
        let id = theirs.id.as_str();
        if let Some(mine) = self.get(id) {
            return Arc::ptr_eq(mine, theirs);
        }
        if self.room_for_one().is_err() || self.fits(&theirs.cost).is_err() {
            return false;
        }
        if let Some(number) = id.strip_prefix("file-").and_then(|n| n.parse::<u32>().ok()) {
            self.next = self.next.max(number);
        }
        self.items.push(Arc::clone(theirs));
        true
    }

    /// Counts on from `other`, whose place this list takes: no id of a stencil file and no title of a new stencil that `other` has given is given here again.
    pub(crate) fn count_on_from(&mut self, other: &OpenedStencils) {
        self.next = self.next.max(other.next);
        self.titled = self.titled.max(other.titled);
    }

    /// Lists the stencil `id` of `other`, which is open for editing there, as it is there. It keeps its id and is not refused for room: it holds changes of the person. A stencil here that
    /// stands on its file was read from that file and goes; one that only has its id is given another. Call [`OpenedStencils::count_on_from`] first, so that the other id is free.
    pub(crate) fn carry(&mut self, other: &OpenedStencils, id: &str) {
        let Some(theirs) = other.items.iter().find(|held| held.id == id) else { return };
        if let Some(path) = theirs.file_path() {
            self.items.retain(|held| !held.is_file(path));
        }
        if let Some(at) = self.items.iter().position(|held| held.id == id) {
            let free = self.next_id();
            // A stencil with an id that `other` gave to another stencil was read for this session alone, so nothing else holds it.
            match self.items.get_mut(at).and_then(Arc::get_mut) {
                Some(held) => held.id = free,
                None => drop(self.items.remove(at)),
            }
        }
        self.items.push(Arc::clone(theirs));
    }
}
