//! The parameter struct of comparing a page with its baseline.

use diacraft_doc::Page;

use super::Fills;
use crate::index::PageShapes;
use crate::limits::Limits;
use crate::write::elements::layers::NewLayer;
use crate::write::styling::stylemap::PageEdit;

/// The arguments of [`super::compare_page`].
pub(super) struct ComparePage<'a, 'd> {
    pub(super) fills: &'a Fills<'d>,
    pub(super) at: usize,
    pub(super) doc: &'d Page,
    pub(super) base: &'d Page,
    pub(super) indexes: (&'a PageShapes, &'a PageShapes),
    pub(super) tier2_in_file: &'a PageShapes,
    pub(super) size: Option<PageEdit>,
    pub(super) markup: Option<std::sync::Arc<diacraft_doc::Section>>,
    pub(super) added: &'a [NewLayer],
    pub(super) limits: &'a Limits,
}
