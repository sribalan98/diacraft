//! The ids given in one part.

use std::collections::HashMap;
use std::sync::Arc;

use super::kept;
use super::lead::Lead;

/// The ids given in one part.
#[derive(Default)]
pub(super) struct Ids {
    /// Where the row of each id given leads, by the id in lower case.
    pub(super) by_id: HashMap<String, (String, String, bool)>,
    /// The id of the first row given to each place.
    pub(super) by_lead: HashMap<(String, String, bool), String>,
    /// Where each `ForeignData` met in the part leads, by its allocation.
    pub(super) leads: HashMap<usize, Option<Lead>>,
    /// Where each relationship id of kept markup met in the part leads, by the allocation of the kept nodes, the place of the node and the id: the shapes that share their kept nodes ask once.
    pub(super) kept_leads: HashMap<(usize, usize, Arc<str>), Option<Lead>>,
    /// The prefixes declared around the shapes being walked (`kept.rs`): the root of the part, its `Shapes`, and each shape and group on the way down, a chain of frames.
    pub(super) bindings: std::rc::Rc<kept::Frame>,
    n: u32,
}

impl Ids {
    /// The least `rId` no row of the part has: the walk goes up the numbers once, however many are asked for.
    pub(super) fn fresh(&mut self) -> Option<String> {
        loop {
            self.n = self.n.checked_add(1)?;
            let id = format!("rId{}", self.n);
            if !self.by_id.contains_key(&id.to_ascii_lowercase()) {
                return Some(id);
            }
        }
    }
}
