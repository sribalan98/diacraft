//! What a draw.io import's room holds while it is finished: the limit, the model and its routing snapshots, and the charges against them.

use super::{CURRENT, scratch_room};
use crate::draw::Problem;
use diacraft_doc::Document;
use diacraft_sheetxml::model::{Released, grown, held_bytes_of};

#[derive(Debug)]
pub(super) struct Live {
    pub(super) limit: u64,
    pub(super) current: Document,
    pub(super) snapshots: Vec<Document>,
    /// A fast upper estimate of the live versions. Only a count of distinct allocations can refuse a charge.
    pub(super) model: u64,
    pub(super) exact: bool,
    pub(super) scratch: u64,
    pub(super) refused: bool,
}

impl Live {
    pub(super) fn admitted_scratch(&mut self, additional: u64) -> Option<u64> {
        let (scratch, model_limit) = scratch_room(self.limit, self.scratch, additional)?;
        crate::tally::io::room_finish_peaks(&self.snapshots, &self.current, self.model, scratch);
        if self.model > model_limit && !self.exact {
            self.model = held_bytes_of(self.snapshots.iter().chain([&self.current]), u64::MAX);
            self.exact = true;
        }
        (self.model <= model_limit).then_some(scratch)
    }

    /// Follow the changed chunks. The fast path never walks the unchanged parts of a large drawing for each page or each route.
    pub(super) fn observe(&mut self, doc: &Document) {
        let old = std::mem::replace(&mut self.current, doc.clone());
        let added = grown(&old, doc, u64::MAX).bytes;
        let freed = Released::new().release(&old).bytes;
        drop(old);
        self.model = self.model.saturating_sub(freed).saturating_add(added);
        self.exact &= added == 0 && freed == 0;
        if self.admitted_scratch(0).is_none() {
            self.refused = true;
        }
    }
}

/// A model change precedes another evaluation. Outside an import this does no accounting.
pub(crate) fn observe(doc: &Document) -> Result<(), Problem> {
    CURRENT.with_borrow(|room| {
        if let Some(room) = room {
            let mut live = room.lock();
            live.observe(doc);
            if live.refused {
                return Err(Problem::failed("there is not enough memory to finish the drawing"));
            }
        }
        Ok(())
    })
}
