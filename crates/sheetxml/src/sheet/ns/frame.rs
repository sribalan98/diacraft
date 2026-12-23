//! An open element of the namespace walk: its depth, its ancestors, its default namespace and the prefixes it declares.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::Shared;

pub(super) struct Frame {
    /// How many frames are above this one.
    pub(super) depth: usize,
    /// The 1st, 2nd, 4th, 8th (and so on) ancestor, as far up as there is one: a level ancestor is found in log2 of the distance.
    pub(super) up: Vec<Rc<Frame>>,
    pub(super) id: u64,
    /// The default namespace in force here: this element's own declaration, else the nearest above, else none.
    pub(super) default: Option<Rc<str>>,
    /// The prefixes this element declares, and nothing it inherits.
    pub(super) own: HashMap<String, Rc<str>>,
    /// Prefixes already looked up from this frame, with the answer (`None` for one the open frames above and here do not bind).
    pub(super) asked: RefCell<HashMap<String, Option<Rc<str>>>>,
    pub(super) shared: Rc<Shared>,
}

impl Frame {
    /// The ancestor of this frame at `depth` (itself when `depth` is its own), found by jumps of a power of two; `steps` counts the jumps.
    pub(super) fn ancestor_at(&self, depth: usize, steps: &Cell<u64>) -> Option<&Frame> {
        let mut at = self;
        let mut distance = self.depth.checked_sub(depth)?;
        while distance > 0 {
            let jump = usize::try_from(distance.ilog2()).ok()?;
            at = at.up.get(jump)?;
            steps.set(steps.get().saturating_add(1));
            distance -= 1usize << jump;
        }
        Some(at)
    }
}

impl Drop for Frame {
    /// A frame that is closed is no longer a candidate for the prefixes it declared. Usually it is the last of its prefix's list, since frames close last
    /// first; a caller that holds elements beside each other closes them in any order, and what each close costs is counted with the lookups.
    fn drop(&mut self) {
        if self.own.is_empty() {
            return;
        }
        let mut declared = self.shared.declared.borrow_mut();
        for prefix in self.own.keys() {
            if let Some(list) = declared.get_mut(prefix)
                && list.remove(self.id, &self.shared.steps)
            {
                declared.remove(prefix);
            }
        }
    }
}
