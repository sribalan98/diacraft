//! The figures of one XML tree that [`XmlMetrics`](crate::read::unheld::xml_metrics::XmlMetrics) keeps the largest of: a pure function of the tree, so that they can be taken on another thread than the read's.

use diacraft_opc::xml::{El, Node};

use super::tree_bytes;

/// The figures of one XML tree that [`XmlMetrics`](crate::read::unheld::xml_metrics::XmlMetrics) keeps the largest of: a pure function of the tree, so that they can be taken on another thread than the read's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TreeFigures {
    pub items: usize,
    pub depth: usize,
    pub attr_bytes: usize,
    /// The bytes the tree holds ([`tree_bytes`]).
    pub bytes: u64,
}

impl TreeFigures {
    /// The figures of the tree `root`: its items as `opc` counts them, its depth and its longest attribute, and the bytes it holds. No recursion.
    pub(crate) fn of(root: &El) -> TreeFigures {
        let (mut items, mut deepest, mut longest) = (0usize, 0usize, 0usize);
        let mut stack: Vec<(&El, usize)> = vec![(root, 1)];
        while let Some((el, depth)) = stack.pop() {
            items = items.saturating_add(1);
            deepest = deepest.max(depth);
            for (k, v) in &el.attrs {
                items = items.saturating_add(1);
                longest = longest.max(k.len()).max(v.len());
            }
            for node in &el.children {
                match node {
                    Node::El(child) => stack.push((child, depth + 1)),
                    _ => items = items.saturating_add(1),
                }
            }
        }
        TreeFigures { items, depth: deepest, attr_bytes: longest, bytes: tree_bytes(root) }
    }
}
