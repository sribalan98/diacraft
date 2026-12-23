//! The parameter struct of the master-page writer.

use diacraft_container::xml::El;
use diacraft_doc::{OdfDoc, Page};

use super::Left;
use crate::limits::Limits;
use crate::write::WriteWork;
use crate::write::markup::kept::Bindings;

/// The arguments of [`super::put_master_pages`].
pub(super) struct PutMasterPages<'a> {
    pub(super) masters: &'a mut El,
    pub(super) held: &'a OdfDoc,
    pub(super) slots: &'a [&'a Page],
    pub(super) masters_at: &'a Bindings,
    pub(super) work: &'a mut WriteWork,
    pub(super) limits: &'a Limits,
    pub(super) left: &'a mut usize,
    pub(super) out: &'a mut Left,
}
