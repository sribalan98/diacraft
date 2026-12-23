//! What a direct child of the root element is, and the kind of a node of the tree.

use crate::xml::Node;

/// What a direct child of the root element is, for [`child_spans`](super::child_spans).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    /// An element, with everything in it, from its `<` to the `>` that closes it (or ends it, if it is written empty).
    Element,
    /// Text, character references included: a run of them is one child, as the tree makes one.
    Text,
    /// A CDATA section.
    CData,
    /// A comment.
    Comment,
    /// A processing instruction.
    Pi,
}

impl From<&Node> for SpanKind {
    /// The kind of span the bytes of `node` make when the tree is written.
    fn from(node: &Node) -> SpanKind {
        match node {
            Node::El(_) => SpanKind::Element,
            Node::Text(_) => SpanKind::Text,
            Node::CData(_) => SpanKind::CData,
            Node::Comment(_) => SpanKind::Comment,
            Node::Pi { .. } => SpanKind::Pi,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/container/src/xml/out/span_kind/tests.rs"]
mod tests;
