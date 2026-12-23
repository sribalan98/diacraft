//! A row of a section.

use super::{RowKey, put};
use crate::DocError;
use crate::catalogue::{Keying, keying};
use crate::held::odf::OdfRow;
use crate::parts::package::Ext;
use crate::sheet::cell::Cell;
use crate::sheet::name::CellName;
use crate::sheet::order::{CellPlace, Cells};
use crate::sheet::raw::{Passthrough, RawAttrs};
use std::sync::Arc;

/// A row of a section.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// `N`, in a section keyed by name.
    pub name: Option<Arc<str>>,
    /// `IX`, in a section keyed by index. An absent `IX` is the number of rows before this one:
    /// the reader gives the row that number, so it is a key like any other.
    pub ix: Option<u32>,
    /// `LocalName`: the localised name beside the universal `N`.
    pub local_name: Option<Arc<str>>,
    /// `T`: the row type, in `Geometry` and `Connection` (`MoveTo`, `LineTo`, ...). Verbatim: a type no spec lists is kept.
    pub row_type: Option<Arc<str>>,
    /// `Del`: the row is deleted here, so its inherited values are not.
    pub del: bool,
    pub cells: Cells,
    pub raw: RawAttrs,
    pub passthrough: Passthrough,
    /// The row's ODF data (a glue point held exactly, a paragraph or run's automatic style name) and the VSDX elements and unknown `.diacraft` content it
    /// had no slot for. Filled by the `.odg`, VSDX and `.diacraft` readers.
    pub ext: Ext<OdfRow>,
}

impl Row {
    /// The row of the index `ix` that holds `cells`, of the row type `kind` when one is given. A name given twice keeps its last cell.
    pub fn indexed(ix: u32, kind: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
        let mut row = Row { ix: Some(ix), row_type: kind.map(Arc::from), ..Row::default() };
        for (name, cell) in cells {
            row.cells.put(name, cell);
        }
        Arc::new(row)
    }

    /// Puts `cell` under `name` among the row's cells, and moves the nodes that stood among them: a new cell goes ahead of the nodes that stood after the cell before it. → the cell it
    /// replaced. Refused past [`MAX_CELLS_PER_CONTAINER`](crate::sheet::MAX_CELLS_PER_CONTAINER).
    pub fn put_cell(&mut self, name: &CellName, cell: Cell) -> Result<Option<Cell>, DocError> {
        put(&mut self.cells, &mut self.passthrough, name, cell, CellPlace::Row(""))
    }

    /// The row's key in a section called `section`: by `N` where the section is keyed by name, by `IX` where it is keyed by
    /// index, and by `N` when there is one in a section keyed either way. `None` for a row with
    /// neither.
    pub fn key(&self, section: &str) -> Option<RowKey> {
        let by_name = || self.name.as_ref().map(|n| RowKey::Name(Arc::clone(n)));
        let by_index = || self.ix.map(RowKey::Ix);
        match keying(section) {
            Keying::Indexed => by_index().or_else(by_name),
            Keying::Named | Keying::Either => by_name().or_else(by_index),
        }
    }

    pub(super) fn has_key(&self, keying: Keying, key: &RowKey) -> bool {
        let by_name = |name: &str| self.name.as_deref() == Some(name);
        let by_index = |ix: u32| self.ix == Some(ix);
        match (keying, key) {
            (Keying::Indexed, RowKey::Ix(ix)) => by_index(*ix),
            (Keying::Indexed, RowKey::Name(n)) => self.ix.is_none() && by_name(n),
            (_, RowKey::Name(n)) => by_name(n),
            (_, RowKey::Ix(ix)) => self.name.is_none() && by_index(*ix),
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/sheet/row/tests.rs"]
mod tests;
