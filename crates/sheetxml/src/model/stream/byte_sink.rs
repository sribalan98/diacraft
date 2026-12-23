//! A part written as the bytes of an XML document, held to the bytes and the levels a part may have: refused at the child that passes one, before the next is made.

use diacraft_container::xml::{El, Node, RootWriter};

use super::super::save::items_and_depth;
use super::{CodecError, PartSink};

/// A part written as the bytes of an XML document, held to the bytes and the levels a part may have: refused at the child that passes one, before the next is made.
pub(in crate::model) struct ByteSink {
    writer: Option<RootWriter>,
    cap: u64,
    error: (&'static str, u64),
    /// The most levels of nested elements the part may have, the root among them.
    levels: usize,
}

impl ByteSink {
    /// A sink for a part of at most `cap` bytes, refused as `error` says.
    pub(in crate::model) fn new(cap: u64, error: (&'static str, u64)) -> ByteSink {
        ByteSink { writer: None, cap, error, levels: usize::MAX }
    }

    /// This sink, which refuses a part that nests elements past `levels` levels.
    pub(in crate::model) fn with_levels(mut self, levels: usize) -> ByteSink {
        self.levels = levels;
        self
    }

    /// The part's bytes, once every child is given.
    pub(in crate::model) fn finish(self) -> Result<Vec<u8>, CodecError> {
        let bytes = self.writer.ok_or_else(|| CodecError::malformed("document", "a part with no root"))?.finish();
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > self.cap {
            return Err(CodecError::Limit { what: self.error.0, max: self.error.1 });
        }
        Ok(bytes)
    }

    fn within(&self) -> Result<(), CodecError> {
        let held = self.writer.as_ref().map_or(0, RootWriter::len);
        if u64::try_from(held).unwrap_or(u64::MAX) > self.cap { Err(CodecError::Limit { what: self.error.0, max: self.error.1 }) } else { Ok(()) }
    }
}

impl PartSink for ByteSink {
    fn head(&mut self, root: &El) -> Result<(), CodecError> {
        self.writer = Some(RootWriter::begin(root, true)?);
        self.within()
    }

    fn child(&mut self, node: Node) -> Result<(), CodecError> {
        if let Node::El(el) = &node
            && items_and_depth(el).1 >= self.levels
        {
            return Err(CodecError::Limit { what: "levels of nested elements in one part", max: u64::try_from(self.levels).unwrap_or(u64::MAX) });
        }
        match self.writer.as_mut() {
            Some(writer) => writer.child(&node)?,
            None => return Err(CodecError::malformed("document", "a child of a part before its root")),
        }
        self.within()
    }
}
