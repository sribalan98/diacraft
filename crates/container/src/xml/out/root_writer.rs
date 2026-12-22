//! A document written **one child of its root at a time**, for a part whose tree is never held whole: the declaration (when asked), the root's start tag, each child as it is given, and the end tag.

use crate::xml::{El, Node};

use super::{XmlWriteError, cdata, check_attributes, check_name, comment, escape_attribute, pi, text, write_element};

/// A document written **one child of its root at a time**, for a part whose tree is never held whole: the declaration (when asked), the root's start tag, each child as it
/// is given, and the end tag. What it makes is what [`to_bytes`](crate::xml::to_bytes) makes of the root with those children, byte for byte (the start tag is left open until the first child
/// or the end says whether the root is empty: `<a/>` and not `<a></a>`). It holds the bytes it has written, and gives them with [`RootWriter::finish`].
pub struct RootWriter {
    out: Vec<u8>,
    name: String,
    children: bool,
}

impl RootWriter {
    /// Starts a document: the XML declaration when `declaration` is true, and the start tag of `head` (its name and its attributes: the children it holds, if any, are not
    /// written).
    pub fn begin(head: &El, declaration: bool) -> Result<RootWriter, XmlWriteError> {
        check_name(&head.name)?;
        check_attributes(head)?;
        let mut out = Vec::new();
        if declaration {
            out.extend_from_slice(b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\r\n");
        }
        out.push(b'<');
        out.extend_from_slice(head.name.as_bytes());
        for (k, v) in &head.attrs {
            out.push(b' ');
            out.extend_from_slice(k.as_bytes());
            out.extend_from_slice(b"=\"");
            escape_attribute(&mut out, v)?;
            out.push(b'"');
        }
        Ok(RootWriter { out, name: head.name.clone(), children: false })
    }

    /// Writes one child of the root, and everything in it. A refused child leaves none of its bytes in the document.
    pub fn child(&mut self, node: &Node) -> Result<(), XmlWriteError> {
        if !self.children {
            self.out.push(b'>');
            self.children = true;
        }
        let start = self.out.len();
        let result = match node {
            Node::El(e) => write_element(&mut self.out, e),
            Node::Text(t) => text(&mut self.out, t, "text"),
            Node::CData(c) => cdata(&mut self.out, c),
            Node::Comment(c) => comment(&mut self.out, c),
            Node::Pi { target, data } => pi(&mut self.out, target, data),
        };
        if result.is_err() {
            self.out.truncate(start);
        }
        result
    }

    /// The bytes written so far, the declaration and the start tag included (the end tag is not written yet).
    pub fn len(&self) -> usize {
        self.out.len()
    }

    /// Whether nothing has been written (never so once [`RootWriter::begin`] has made one).
    pub fn is_empty(&self) -> bool {
        self.out.is_empty()
    }

    /// Ends the document: the root's end tag, or `/>` when it had no children. Gives the bytes.
    pub fn finish(mut self) -> Vec<u8> {
        if self.children {
            self.out.extend_from_slice(b"</");
            self.out.extend_from_slice(self.name.as_bytes());
            self.out.push(b'>');
        } else {
            self.out.extend_from_slice(b"/>");
        }
        self.out
    }
}
