//! The text of a document, decoded: what [`XmlText::pull`] reads a stream from.

use std::borrow::Cow;

use crate::limits::XmlLimits;

use super::{El, Encoding, ParseOptions, Parser, Pull, XmlError, decode};

/// The text of a document, decoded: what [`XmlText::pull`] reads a stream from. UTF-8 is read where it is, and UTF-16 is made into a string of its own, which is held
/// as long as this is ([`ParseSize::copy_bytes`](crate::xml::ParseSize::copy_bytes) says how much).
pub struct XmlText<'b> {
    text: Cow<'b, str>,
    encoding: Encoding,
    mark: usize,
}

/// What a stream of an XML document may be ([`XmlText::pull`]): the limits of one tree, which apply to the root's start tag and to each child of the root on its own,
/// and the items of the whole document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullLimits {
    /// The limits of a tree. `max_nodes` is the most items **one child of the root** may have (and the root's own start tag, with its attributes, counts toward the
    /// document's); the depth is counted from the root, as a tree's is.
    pub xml: XmlLimits,
    /// The most items the whole document may have: every element, attribute, text run, comment and instruction, in the children and outside them.
    pub max_document_nodes: usize,
}

impl<'b> XmlText<'b> {
    /// Decodes `bytes` (UTF-8 or UTF-16, with or without a byte order mark), refusing what [`parse`](crate::xml::parse) refuses of the bytes' encoding.
    pub fn new(bytes: &'b [u8]) -> Result<XmlText<'b>, XmlError> {
        let (text, encoding, mark) = decode(bytes)?;
        Ok(XmlText { text, encoding, mark })
    }

    /// The document's text as it was decoded (UTF-8 as it is, UTF-16 as the string made of it): what a caller that scans a part for a name reads, once, without making a tree.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Begins to read the document as a stream: gives the root's start tag (its name and attributes, and no children) and a [`Pull`] that gives each child of the root
    /// whole, one at a time, so that what is held is one child's tree and not the document's. **What a tree would refuse, a stream refuses**: the same
    /// documents are well-formed, with the same refusals, at the child they are found in (a part that is damaged late has given its earlier children), and
    /// [`Pull::finish`] reads what follows the root.
    pub fn pull(&self, limits: &PullLimits, options: ParseOptions) -> Result<(Pull<'_>, El), XmlError> {
        let mut parser = Parser::new(&self.text, self.encoding, self.mark, &limits.xml, options);
        parser.stream = true;
        parser.max_total = limits.max_document_nodes;
        let head = parser.root_head()?;
        Ok((Pull { parser }, head))
    }
}
