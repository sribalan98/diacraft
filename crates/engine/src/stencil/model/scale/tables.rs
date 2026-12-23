//! A table and its index by stencil id.

use std::collections::HashMap;

use super::master_scale::MasterScale;
use super::stencil_scale::StencilScale;

/// A table and its index by stencil id.
pub(crate) struct Tables {
    pub(super) index: HashMap<&'static str, &'static StencilScale>,
}

impl Tables {
    /// The index of `rows`: each stencil id and each `also` id to its row, the first row of an id.
    pub(crate) fn new(rows: &'static [StencilScale]) -> Tables {
        let mut index = HashMap::with_capacity(rows.len());
        for row in rows {
            for id in std::iter::once(row.stencil).chain(row.also.iter().copied()) {
                index.entry(id).or_insert(row);
            }
        }
        Tables { index }
    }

    /// The row of the stencil `id`.
    pub(crate) fn row(&self, id: &str) -> Option<&'static StencilScale> {
        self.index.get(id).copied()
    }

    /// The row and the master entry of the master `id`.
    pub(crate) fn of_master(&self, id: &str) -> Option<(&'static StencilScale, Option<&'static MasterScale>)> {
        let (stencil, local) = split_id(id)?;
        let row = self.row(stencil)?;
        Some((row, row.master(local)))
    }
}

/// The stencil part and the master part of a master's id: `walls-shell-structure.door` is (`walls-shell-structure`, `door`). A specification's form with a slash
/// (`walls-shell-structure/door`) splits the same way. `None` for an id with neither.
pub(crate) fn split_id(id: &str) -> Option<(&str, &str)> {
    id.split_once(['.', '/'])
}
