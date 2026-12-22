//! The ids found in one kept node, and what its walk has spent.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::RawAttrs;

use super::frame::Frame;
use super::{KeptId, MAX_IDS_PER_NODE, is_rel_id, may_be_id, pairs};

/// The most attributes of one kept node that may be relationship ids (`p:id`) that are looked up: past them the walk of the node ends (a labelled choice, four times the ids that get rows).
pub(in crate::write::foreign::page_rows) const MAX_TRIES_PER_NODE: usize = 4 * MAX_IDS_PER_NODE;

/// The ids found in one kept node, and what its walk has spent.
pub(super) struct Found<'k> {
    pub(super) at: usize,
    pub(super) seen: HashSet<&'k str>,
    pub(super) tries: usize,
}

impl<'k> Found<'k> {
    /// Looks at the attributes of an element whose frame is `frame`, and puts the relationship ids among them in `out`. → whether the node's caps are reached, which ends its walk.
    pub(super) fn look(&mut self, attrs: &'k RawAttrs, frame: &Frame, out: &mut Vec<KeptId>) -> bool {
        for (name, value) in pairs(attrs) {
            if !may_be_id(name) {
                continue;
            }
            if self.seen.len() >= MAX_IDS_PER_NODE || self.tries >= MAX_TRIES_PER_NODE {
                return true;
            }
            self.tries += 1;
            if is_rel_id(frame, name) && self.seen.insert(value) {
                out.push(KeptId { at: self.at, id: Arc::clone(value) });
            }
        }
        false
    }
}
