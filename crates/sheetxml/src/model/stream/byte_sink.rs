//! A part written as the bytes of an XML document, held to the bytes a part may have: refused at the child that passes them, before the next is made.

use diacraft_container::xml::{El, Node, RootWriter};

use super::{CodecError, PartSink};

/// A part written as the bytes of an XML document, held to the bytes a part may have: refused at the child that passes them, before the next is made.
pub(in crate::model) struct ByteSink {
    writer: Option<RootWriter>,
    cap: u64,
    error: (&'static str, u64),
}

impl ByteSink {
    /// A sink for a part of at most `cap` bytes, refused as `error` says.
    pub(in crate::model) fn new(cap: u64, error: (&'static str, u64)) -> ByteSink {
        ByteSink { writer: None, cap, error }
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
        match self.writer.as_mut() {
            Some(writer) => writer.child(&node)?,
            None => return Err(CodecError::malformed("document", "a child of a part before its root")),
        }
        self.within()
    }
}
