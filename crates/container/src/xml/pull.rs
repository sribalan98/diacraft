//! The children of the root of a document, read one at a time ([`XmlText::pull`](crate::xml::XmlText::pull)(crate::xml::XmlText::pull)).

use super::{El, Parser, XmlError};

/// The children of the root of a document, read one at a time ([`XmlText::pull`](crate::xml::XmlText::pull)).
pub struct Pull<'t> {
    pub(super) parser: Parser<'t>,
}

impl Pull<'_> {
    /// The next child element of the root, with everything in it, or `None` when the root ends. A text, a comment or an instruction directly under the root is read
    /// and let go: only elements are given.
    pub fn next_child(&mut self) -> Result<Option<El>, XmlError> {
        self.parser.next_child()
    }

    /// Reads what is left of the document, the children not yet given included, and refuses what a tree would: a root that is never closed, a second root, text after
    /// the root.
    pub fn finish(&mut self) -> Result<(), XmlError> {
        self.parser.finish()
    }

    /// Sets the most items **the next child** may have, in place of the limit the stream was begun with: a reader that holds a tree beside a budget that changes as it reads
    /// (a child whose tree is more than what the memory is sized for takes the room of what the model has not spent) gives each child the room it has then. It applies from
    /// the child that is read next, and a child that is read refuses past it as a tree of that limit would.
    pub fn set_child_items(&mut self, max_nodes: usize) {
        self.parser.limits.max_nodes = max_nodes;
    }

    /// The items of the child [`Pull::next_child`] gave last, as its tree counts them (each element, attribute, text, comment and instruction under and including it): what
    /// the tree that was given holds. Zero before a child is given.
    pub fn last_child_items(&self) -> usize {
        self.parser.last_child_nodes
    }

    /// The events read so far, in the units of [`Work::xml_events`](crate::work::Work::xml_events).
    pub fn events(&self) -> u64 {
        self.parser.events
    }

    /// How far into the decoded text the stream has read, in bytes of it (UTF-8, whatever the document was written in): after the root's start tag when the stream is
    /// begun, at the end of the child [`Pull::next_child`] gave last, and at the end of the document once [`Pull::finish`] has read it. A reader that caps the text of each
    /// child of the root measures a child by the difference of the position before it and after.
    pub fn position(&self) -> usize {
        usize::try_from(self.parser.reader.buffer_position()).unwrap_or(usize::MAX)
    }
}
