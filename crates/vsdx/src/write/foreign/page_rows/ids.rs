//! The relationship ids of one part.

use std::collections::HashMap;
use std::sync::Arc;

use super::{Lead, Led, kept};
use crate::write::trees::parts::least_free_rid;

/// What was found for a shape, and the part it said its ids belong to: another shape of the same allocation that says another part asks again.
pub(super) struct Asked<T> {
    pub(super) said: Option<String>,
    pub(super) found: T,
}

/// The ids given in one part.
#[derive(Default)]
pub(super) struct Ids {
    /// Where the row of each id given leads, by the id in lower case.
    pub(super) by_id: HashMap<String, (String, String, bool)>,
    /// The id of the first row given to each place.
    pub(super) by_lead: HashMap<(String, String, bool), String>,
    /// Where each `ForeignData` met in the part leads, by its allocation, and whether it is written without what its relationship leads to.
    pub(super) leads: HashMap<usize, Asked<(Option<Lead>, bool)>>,
    /// Where each relationship id of kept markup met in the part leads, by the allocation of the kept nodes, the place of the node and the id: the shapes that share their kept nodes ask once.
    pub(super) kept_leads: HashMap<(usize, usize, Arc<str>), Asked<Led>>,
    /// The prefixes declared around the shapes being walked (`kept.rs`): the root of the part, its `Shapes`, and each shape and group on the way down, a chain of frames.
    pub(super) bindings: std::rc::Rc<kept::Frame>,
    /// The shapes of the part written without what their relationships lead to, since that is not known.
    pub(super) unclear: usize,
    n: u32,
}

impl Ids {
    /// The least `rId` no row of the part has: the walk goes up the numbers once, however many are asked for.
    pub(super) fn fresh(&mut self) -> Option<String> {
        least_free_rid(&mut self.n, |key| self.by_id.contains_key(key), |_| {})
    }
}
