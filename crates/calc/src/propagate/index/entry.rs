//! One reader in the graph, and where a walk of the page found it.

use super::PHASE_SHIFT;
use crate::propagate::affected::Reader;

/// One reader in the graph, and where a walk of the page found it.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(super) ord: u64,
    pub(crate) reader: Reader,
    /// For a reader whose reference finds no sheet: the `ID` a plain `Sheet.<id>` names (`affected::Found::dangling`), else `None`.
    pub(crate) named: Option<u32>,
    /// For a reader whose reference finds no sheet: whether it is a plain `Sheet.<id>` read for an instance, which looks among the instance's members only
    /// (`affected::through_members`), so that a shape added to the page cannot be what it names.
    pub(super) members_only: bool,
}

impl Entry {
    pub(crate) fn new(ord: u64, reader: Reader) -> Entry {
        Entry { ord, reader, named: None, members_only: false }
    }

    pub(crate) fn phase(&self) -> u64 {
        self.ord >> PHASE_SHIFT
    }
}
