//! The largest figures of the XML trees the reader parsed, for the report.

use diacraft_opc::xml::El;

use super::tree_figures::TreeFigures;

/// The largest figures of the XML trees the reader parsed, for the report.
#[derive(Default, Clone, Copy)]
pub(crate) struct XmlMetrics {
    pub items: usize,
    pub depth: usize,
    pub attr_bytes: usize,
    /// The most bytes the tree of one part held (`tree_bytes`).
    pub tree_bytes: u64,
}

impl XmlMetrics {
    /// Folds in the tree `root`: its items as `opc` counts them, its depth and its longest attribute. No recursion. The bytes it holds are given back.
    pub(crate) fn note(&mut self, root: &El) -> u64 {
        self.merge(&TreeFigures::of(root))
    }

    /// Folds in the figures of a tree taken already ([`TreeFigures::of`]), and gives the bytes it holds.
    pub(crate) fn merge(&mut self, figures: &TreeFigures) -> u64 {
        self.items = self.items.max(figures.items);
        self.depth = self.depth.max(figures.depth);
        self.attr_bytes = self.attr_bytes.max(figures.attr_bytes);
        self.tree_bytes = self.tree_bytes.max(figures.bytes);
        figures.bytes
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/read/unheld/xml_metrics/tests.rs"]
mod tests;
