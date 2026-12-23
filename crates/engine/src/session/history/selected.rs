//! What was selected when a step was made, kept beside the name of the step for the steps whose Undo selects it again (a Delete or a Cut): the page, and the `ID`s the command was given, each once, in their order.

use std::collections::HashSet;
use std::sync::Arc;

/// What was selected when a step was made, kept beside the name of the step for the steps whose Undo selects it again (a Delete or a Cut): the page, and the `ID`s the
/// command was given, each once, in their order. The list is no longer than a command takes (`MAX_IDS`).
#[derive(Clone, Debug)]
pub(crate) struct Selected {
    pub(crate) page: u32,
    pub(crate) ids: Arc<[u32]>,
}

impl Selected {
    /// What a command that was given `ids` on `page` keeps.
    pub(crate) fn of(page: u32, ids: &[u32]) -> Self {
        let mut seen = HashSet::with_capacity(ids.len());
        Selected { page, ids: ids.iter().copied().filter(|id| seen.insert(*id)).collect() }
    }

    /// The bytes the list holds, charged to the step that keeps it.
    pub(super) fn bytes(&self) -> u64 {
        u64::try_from(std::mem::size_of_val(&*self.ids)).unwrap_or(u64::MAX)
    }
}
