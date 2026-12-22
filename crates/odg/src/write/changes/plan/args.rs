//! The parameter structs of the page plan's helpers.

use std::collections::HashSet;

use super::super::compare::{Level, PageDiff};
use super::ZState;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::ScanPage;

/// The arguments of [`super::super::plan::verify_z`].
pub(super) struct VerifyZ<'a, 'e, 'w> {
    pub(super) ed: &'a mut Editor<'e, 'w>,
    pub(super) scan: &'a ScanPage,
    pub(super) doc_order: &'a [u32],
    pub(super) modelled: &'a HashSet<u32>,
    pub(super) pseudo: usize,
    pub(super) zs: &'a [Option<i64>],
    pub(super) z: &'a ZState,
    pub(super) model: &'a [u32],
}

/// The arguments of [`super::super::plan::reorder_with_new`].
pub(super) struct ReorderWithNew<'a, 'e, 'w> {
    pub(super) ed: &'a mut Editor<'e, 'w>,
    pub(super) scan: &'a ScanPage,
    pub(super) level: &'a Level,
    pub(super) diff: &'a PageDiff,
    pub(super) modelled: &'a HashSet<u32>,
    pub(super) kids: &'a mut Vec<u32>,
    pub(super) texts: Vec<String>,
    pub(super) pseudo: usize,
}
