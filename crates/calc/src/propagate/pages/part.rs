//! What one part the pages do not hold (a style, a master) has in the listing, with the allocation it was made for.

use std::sync::Arc;

use crate::eval::Evaluator;

use super::Entry;

/// What one part the pages do not hold (a style, a master) has in the listing, with the allocation it was made for.
#[derive(Debug)]
pub(super) struct Part<T> {
    pub(super) part: Arc<T>,
    pub(super) sheets: Vec<Entry>,
    pub(super) bytes: u64,
}

impl<T> Part<T> {
    pub(super) fn new(part: &Arc<T>) -> Part<T> {
        Part { part: Arc::clone(part), sheets: Vec::new(), bytes: 0 }
    }

    /// Lists `sheet` with what it names, charged to the commit's memory. `false` when the memory ran out.
    pub(super) fn add(&mut self, ev: &mut Evaluator<'_, '_>, entry: Option<Entry>) -> bool {
        let Some(entry) = entry else { return true };
        if !ev.ctx.hold_bytes(entry.bytes) {
            return false;
        }
        self.bytes = self.bytes.saturating_add(entry.bytes);
        self.sheets.push(entry);
        true
    }
}
