//! What the harness found in a document that read.

use std::collections::BTreeMap;

use super::{Calls, CellTally};

/// What the harness found in a document that read.
pub(in crate::oracle) struct Findings {
    pub(super) cells: BTreeMap<(&'static str, &'static str), CellTally>,
    pub(super) cells_unlisted: CellTally,
    pub(super) calls: Calls,
    pub(super) errors: BTreeMap<&'static str, u64>,
    pub(super) units: BTreeMap<&'static str, u64>,
    pub(super) values: BTreeMap<&'static str, u64>,
    pub(super) triggers: BTreeMap<&'static str, u64>,
    pub cached_formula_cells: u64,
    pub(super) glued_connectors: u64,
    pub(super) reserved_user_rows: BTreeMap<&'static str, u64>,
}

impl Findings {
    pub(super) fn new() -> Findings {
        Findings {
            cells: BTreeMap::new(),
            cells_unlisted: CellTally::default(),
            calls: Calls::default(),
            errors: BTreeMap::new(),
            units: BTreeMap::new(),
            values: BTreeMap::new(),
            triggers: BTreeMap::new(),
            cached_formula_cells: 0,
            glued_connectors: 0,
            reserved_user_rows: BTreeMap::new(),
        }
    }
}
