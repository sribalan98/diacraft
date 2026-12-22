//! A tree's elements in document order, each with its digest and the number of elements in it (itself included), so that the first child of the element at `i` is at `i + 1` and each next one is after the last one's elements.

use crate::vocab;
use diacraft_container::xml::{El, Node};

/// A tree's elements in document order, each with its digest and the number of elements in it (itself included), so that the first child
/// of the element at `i` is at `i + 1` and each next one is after the last one's elements.
pub(super) struct Flat<'t> {
    pub(super) els: Vec<&'t El>,
    pub(super) digest: Vec<u128>,
    pub(super) size: Vec<usize>,
    /// Each element's label, and its attributes' labels, the attributes of the element at `i` from `attr_start[i]` on, in their order.
    pub(super) labels: Vec<&'static str>,
    pub(super) attr_labels: Vec<&'static str>,
    pub(super) attr_start: Vec<usize>,
}

impl<'t> Flat<'t> {
    pub(super) fn el(&self, i: usize) -> Option<&'t El> {
        self.els.get(i).copied()
    }

    pub(super) fn digest(&self, i: usize) -> u128 {
        self.digest.get(i).copied().unwrap_or_default()
    }

    /// The label of the element at `i`.
    pub(super) fn label(&self, i: usize) -> &'static str {
        self.labels.get(i).copied().unwrap_or(vocab::UNLISTED)
    }

    /// The label of the `j`-th attribute of the element at `i`.
    pub(super) fn attr_label(&self, i: usize, j: usize) -> &'static str {
        self.attr_start.get(i).and_then(|start| start.checked_add(j)).and_then(|at| self.attr_labels.get(at)).copied().unwrap_or(vocab::UNLISTED)
    }

    /// The indexes of the child elements of the element at `i`, in order.
    pub(super) fn children(&self, i: usize) -> Vec<usize> {
        let Some(el) = self.el(i) else { return Vec::new() };
        let mut out = Vec::new();
        let mut child = i + 1;
        for node in &el.children {
            if let Node::El(_) = node {
                out.push(child);
                child = child.saturating_add(self.size.get(child).copied().unwrap_or(1));
            }
        }
        out
    }
}
