//! What a copy from another drawing knows besides its shapes: which of its masters' ids told them apart there, and the hold on the process's memory of what its fragment held.

use crate::memory::Hold;
use crate::stencil::Identity;
use diacraft_doc::Document;
use diacraft_native::fragment::MasterIdentity;
use std::collections::HashMap;

/// What a copy from another drawing knows besides its shapes: which of its masters' ids told them apart there, and the hold on the process's memory of what its fragment held.
#[derive(Debug)]
pub(super) struct Foreign {
    pub(super) masters: HashMap<u32, Identity>,
    _hold: Hold,
}

impl Foreign {
    pub(super) fn new(document: &Document, masters: Vec<MasterIdentity>) -> Foreign {
        let masters =
            masters.into_iter().map(|m| (m.id, Identity { unique_is_unique: m.unique_is_unique, base_is_unique: m.base_is_unique })).collect();
        Foreign { masters, _hold: Hold::new(diacraft_sheetxml::model::held_bytes_of([document], u64::MAX)) }
    }

    pub(super) fn identity(&self, master: u32) -> Option<Identity> {
        self.masters.get(&master).copied()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/foreign/tests.rs"]
mod tests;
