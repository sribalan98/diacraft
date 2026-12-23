//! The empty twins of the work counters, compiled when the `test-support` feature is off: each call that bumps a counter compiles to nothing, so shipped
//! code carries no counter. The counting twins, with what each count is for, are in `unit-tests/crates/doc/test_support/work.rs`.

use crate::{CellAddr, SheetRef};

#[inline]
pub(crate) fn cell_looked_up(_sheet: &SheetRef, _addr: &CellAddr) {}

pub(crate) fn find_visit() {}

pub(crate) fn link_read(_entries: usize) {}

pub(crate) fn order_cells(_cells: usize) {}

pub(crate) fn resolver_built() {}

pub(crate) fn row_table_built() {}

pub(crate) fn section_examined() {}

pub(crate) fn rows_merge(_rows: usize) {}

pub(crate) fn sections_merge(_sections: usize) {}

pub(crate) fn limit_item() {}

pub(crate) fn stamp_item() {}

pub(crate) fn place_reads(_nodes: usize) {}

pub(crate) fn follow_key_reads(_keys: usize) {}

#[inline]
pub(crate) fn list_read() {}

pub(crate) fn list_copied(_elements: usize) {}
