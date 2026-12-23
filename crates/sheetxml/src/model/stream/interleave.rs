//! The unknown nodes of an element that a newer build wrote, put among its children by the number of known elements they followed: as the writer of the whole tree does it ([`Encoder::native_nodes_end`](crate::model::encode::Encoder::native_nodes_end)), a node is written before the known element that is the one after its count, and what is left is written last.

use diacraft_container::xml::Node;
use diacraft_doc::{Kept, RawNode};
use diacraft_sort::SharedSort as _;

use super::{ChildCap, CodecError, Encoder, PartSink};

/// The unknown nodes of an element that a newer build wrote, put among its children by the number of known elements they followed: as the writer of the whole tree does it
/// ([`Encoder::native_nodes_end`](crate::model::encode::Encoder::native_nodes_end)), a node is written before the known element that is the one after its count, and what is left is written last.
pub(super) struct Interleave<'k> {
    nodes: std::iter::Peekable<std::vec::IntoIter<(u32, &'k RawNode)>>,
    elements: u32,
}

impl<'k> Interleave<'k> {
    pub(super) fn new(native: Option<&'k Kept>) -> Interleave<'k> {
        let mut nodes: Vec<(u32, &RawNode)> = native
            .map(|k| {
                k.kept
                    .iter()
                    .filter(|p| !matches!(&p.node, RawNode::Element(r) if super::super::ext::is_keyed(&r.name)))
                    .map(|p| (p.after, &p.node))
                    .collect()
            })
            .unwrap_or_default();
        nodes.shared_sort_by_key(|(after, _)| *after);
        Interleave { nodes: nodes.into_iter().peekable(), elements: 0 }
    }

    /// Gives `node` to the sink, after the unknown nodes that belong before it. **Each unknown node is a child of its own** (`cap`): its items are counted against the cap of a
    /// child and added to the part's, as those of every other child are, and not against the part's as a whole.
    pub(super) fn push(&mut self, enc: &mut Encoder<'_>, sink: &mut dyn PartSink, cap: Option<ChildCap>, node: Node) -> Result<(), CodecError> {
        if matches!(node, Node::El(_)) {
            while let Some((_, n)) = self.nodes.next_if(|(after, _)| *after <= self.elements) {
                let literal = enc.one_child(cap, |enc| enc.literal(n))?;
                sink.child(literal)?;
            }
            self.elements = self.elements.saturating_add(1);
        }
        sink.child(node)
    }

    /// The unknown nodes that followed more known elements than the part has.
    pub(super) fn finish(self, enc: &mut Encoder<'_>, sink: &mut dyn PartSink, cap: Option<ChildCap>) -> Result<(), CodecError> {
        for (_, n) in self.nodes {
            let literal = enc.one_child(cap, |enc| enc.literal(n))?;
            sink.child(literal)?;
        }
        Ok(())
    }
}
