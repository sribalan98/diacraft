//! A section of a sheet.

use super::{Row, RowKey, Rows, put};
use crate::DocError;
use crate::catalogue::keying;
use crate::parts::package::{Ext, Kept};
use crate::sheet::cell::Cell;
use crate::sheet::name::{CellName, SectionName};
use crate::sheet::order::{CellPlace, Cells};
use crate::sheet::raw::{Passthrough, RawAttrs};
use diacraft_sort::SharedSort as _;
use std::sync::Arc;

/// A section of this many rows or fewer is searched by a scan; a larger one has its lookup table.
pub const ROW_SCAN_LIMIT: usize = 32;

/// How many rows from the end a new row's place is looked for through ([`Section::place_for`]): past them the row goes at the end, so that a section whose rows are far out of order costs a write
/// no more than one look through this many.
const ORDER_SCAN: usize = 64;

/// A section of a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// `N`: one of the 17 predefined names, or any other.
    pub name: SectionName,
    /// `IX`, on `Geometry` sections (and only there): their number among the sheet's `Geometry` sections, which a reader
    /// gives an absent one as the count of earlier ones.
    pub ix: Option<u32>,
    /// `Del`: the section is deleted here.
    pub del: bool,
    /// Cells directly under the section: the five flags of a `Geometry` section.
    pub cells: Cells,
    pub rows: Rows,
    pub raw: RawAttrs,
    pub passthrough: Passthrough,
    /// What the element holds that no field reads, tagged by format; see [`crate::package`].
    pub ext: Ext<Kept>,
}

impl Section {
    /// An empty section.
    pub fn new(name: &str, ix: Option<u32>) -> Section {
        Section {
            name: SectionName::new(name),
            ix,
            del: false,
            cells: Cells::new(),
            rows: Rows::new(),
            raw: RawAttrs::new(),
            passthrough: Passthrough::new(),
            ext: Ext::default(),
        }
    }

    /// The first row with this key (a hostile sheet may hold two). A scan of up to [`ROW_SCAN_LIMIT`] rows, and a lookup in the section's
    /// table for more.
    pub fn row(&self, key: &RowKey) -> Option<&Arc<Row>> {
        self.row_position(key).and_then(|at| self.rows.get(at))
    }

    pub(super) fn row_position(&self, key: &RowKey) -> Option<usize> {
        let keying = keying(self.name.as_str());
        if self.rows.len() <= ROW_SCAN_LIMIT {
            return self.rows.iter().position(|r| r.has_key(keying, key));
        }
        self.rows.table(self.name.as_str()).keys.get(key).copied()
    }

    /// Where a row with this key that a write makes goes, in a `Geometry` section, so that **the `IX` of the rows rise through the section**: after the last row whose `IX`
    /// is not above the key's, looked for from the end through at most [`ORDER_SCAN`] rows, and at the end for a key that is a name, a section whose rows are not in order that far back and a row that
    /// is above all of them (the way a run of writes in order goes, at the cost of one look). **Only `Geometry`'s rows are placed**: the order of its rows is the order of its path, which a program
    /// that draws the rows as the file lists them draws (a row of an instance made by a resize after another resize's rows, `IX` 2 after 3 and 4, is the edge it draws last), where the rows of the other
    /// sections are found by their keys, and are put after the others as they always were.
    pub(super) fn place_for(&self, key: &RowKey) -> usize {
        let RowKey::Ix(ix) = key else { return self.rows.len() };
        if self.name.as_str() != "Geometry" {
            return self.rows.len();
        }
        let (mut at, mut scanned) = (self.rows.len(), 0usize);
        while let Some(before) = at.checked_sub(1) {
            match self.rows.get(before).and_then(|row| row.ix) {
                Some(held) if held > *ix => {
                    at = before;
                    scanned += 1;
                    if scanned >= ORDER_SCAN {
                        return self.rows.len();
                    }
                }
                _ => break,
            }
        }
        at
    }

    /// Puts `row` after the others, keeping the lookup table (if one is held) as it goes, so that a run of writes that each make a row is
    /// not a run of rebuilds. The nodes that stood among the section's children move with it: **a row at the end goes ahead of a node that trailed the last row**.
    pub(super) fn push_row(&mut self, row: Row) {
        let old_len = self.rows.len();
        self.rows.push_keeping_table(row, self.name.as_str());
        self.passthrough.children_inserted(self.cells.len(), old_len, &[old_len], true);
    }

    /// Puts `row` among the section's rows at `at` (at the end when that is past them), and moves the nodes that stood among the section's children: a node that stood after the row
    /// before it now stands after the new row, and one that stood before the first row stands there still (see the module `places`). The lookup table of the rows is dropped.
    pub fn insert_row(&mut self, at: usize, row: Arc<Row>) {
        let old_len = self.rows.len();
        let at = at.min(old_len);
        self.rows.insert(at, row);
        self.passthrough.children_inserted(self.cells.len(), old_len, &[at], true);
    }

    /// Puts `row` at `at` as [`Section::insert_row`] does, and **keeps the lookup table of the rows** ([`Rows::insert_keeping_table`]): what a write that makes a row in the middle of a section
    /// uses, so that a run of them is not a run of rebuilds.
    pub(super) fn insert_row_keeping_table(&mut self, at: usize, row: Row) {
        let old_len = self.rows.len();
        let at = at.min(old_len);
        self.rows.insert_keeping_table(at, row, self.name.as_str());
        self.passthrough.children_inserted(self.cells.len(), old_len, &[at], true);
    }

    /// Puts `row` after the others ([`Section::insert_row`]): it goes ahead of a node that trailed the last row.
    pub fn append_row(&mut self, row: Arc<Row>) {
        self.insert_row(usize::MAX, row);
    }

    /// Puts the rows in the order of `key` when they are not (a stable sort), **keeping each node that stood among them with the row it followed**: the nodes go where the rows they
    /// followed went, in the order of their places ([`Passthrough::children_followed`]). A section whose rows are in order is not touched. The lookup table of the rows is dropped
    /// when they move.
    pub fn sort_rows_by_key<K: Ord>(&mut self, key: impl Fn(&Row) -> K) {
        if self.rows.iter().zip(self.rows.iter().skip(1)).all(|(a, b)| key(a) <= key(b)) {
            return;
        }
        let mut order: Vec<usize> = (0..self.rows.len()).collect();
        order.shared_sort_by_key(|at| self.rows.get(*at).map(|row| key(row)));
        let sorted: Vec<Arc<Row>> = order.iter().filter_map(|at| self.rows.get(*at).cloned()).collect();
        if !self.passthrough.is_empty() {
            let before: Vec<usize> = (0..order.len()).collect();
            self.passthrough.children_followed(self.cells.len(), &before, &order);
        }
        *self.rows = sorted;
    }

    /// Puts `cell` under `name` among the section's own cells (the flags of a `Geometry` section), and moves the nodes that stood among them: a new cell goes ahead of the nodes that
    /// stood after the cell before it. → the cell it replaced. Refused past [`MAX_CELLS_PER_CONTAINER`](crate::sheet::MAX_CELLS_PER_CONTAINER).
    pub fn put_cell(&mut self, name: &CellName, cell: Cell) -> Result<Option<Cell>, DocError> {
        put(&mut self.cells, &mut self.passthrough, name, cell, CellPlace::Section)
    }

    /// Whether the section's cells and the cells of each of its rows were read in the same order ([`Cells::same_read_order`]) as those of `other`, which holds as many rows:
    /// **what a sharing of equal sections asks besides `==`**, which does not look at the order.
    pub fn same_cell_order(&self, other: &Section) -> bool {
        self.cells.same_read_order(&other.cells)
            && self.rows.len() == other.rows.len()
            && self.rows.iter().zip(other.rows.iter()).all(|(a, b)| Arc::ptr_eq(a, b) || a.cells.same_read_order(&b.cells))
    }

    /// Takes out the rows at the places `gone` (in rising order) of the section's rows, and moves the nodes that stood among the section's children: those that stood after a row that
    /// went stand after the row before it. The lookup table of the rows is dropped.
    pub fn remove_rows(&mut self, gone: &[usize]) {
        if gone.is_empty() {
            return;
        }
        let old_len = self.rows.len();
        let (mut next, mut at) = (0usize, 0usize);
        self.rows.retain(|_| {
            let out = gone.get(next) == Some(&at);
            next += usize::from(out);
            at += 1;
            !out
        });
        self.passthrough.children_removed(self.cells.len(), old_len, gone);
    }

    /// Keeps the rows `keep` says and takes out the others, in **one pass** over the rows, moving the nodes as [`Section::remove_rows`] does (a `retain` for each row would make the
    /// lookup table again for each).
    pub fn retain_rows(&mut self, mut keep: impl FnMut(&Row) -> bool) {
        let gone: Vec<usize> = self.rows.iter().enumerate().filter(|(_, row)| !keep(row)).map(|(at, _)| at).collect();
        self.remove_rows(&gone);
    }
}
