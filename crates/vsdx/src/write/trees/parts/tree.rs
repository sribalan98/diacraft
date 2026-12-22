//! A part's tree, and the bytes before and after its root (a byte order mark, the XML declaration, parts::comments), which the tree does not hold.

use diacraft_opc::xml::{self, El, XmlLimits};

use crate::VsdxError;
use crate::write::WriteError;

/// A part's tree, and the bytes before and after its root (a byte order mark, the XML declaration, comments), which the tree does not hold.
pub(in crate::write) struct Tree {
    pub root: El,
    pub prolog: Vec<u8>,
    pub epilog: Vec<u8>,
    /// Whether a part with no prolog of its own is written with the standard XML declaration. False for a solution part: the solution parts of the files the VSDX application writes
    /// have none, and it logs an invalid parameter for one that starts with a declaration.
    declare: bool,
}

impl Tree {
    /// Parses the part `name`, within the default XML limits.
    pub(in crate::write) fn parse(name: &str, bytes: &[u8]) -> Result<Tree, WriteError> {
        let root =
            xml::parse_with(bytes, &XmlLimits::default()).map_err(|error| WriteError::Original(VsdxError::Xml { part: name.to_owned(), error }))?;
        let (prolog, epilog) = match xml::split_document(bytes) {
            Some((start, end)) => (bytes.get(..start).unwrap_or_default().to_vec(), bytes.get(end..).unwrap_or_default().to_vec()),
            None => (Vec::new(), Vec::new()),
        };
        Ok(Tree { root, prolog, epilog, declare: true })
    }

    /// A tree for a part that is new: a standard declaration and a root.
    pub(in crate::write) fn new(root: El) -> Tree {
        Tree { root, prolog: Vec::new(), epilog: Vec::new(), declare: true }
    }

    /// A tree for a part that is new and has **no XML declaration**: DiaCraft's solution part.
    pub(in crate::write) fn bare(root: El) -> Tree {
        Tree { root, prolog: Vec::new(), epilog: Vec::new(), declare: false }
    }

    /// Makes the part be written with no XML declaration: the one it was read with is dropped, with the line end after it, and a part that had none is not given one. What else
    /// stands before the root (a byte order mark, comments) is the file's own and stays.
    pub(in crate::write) fn drop_declaration(&mut self) {
        self.prolog = without_declaration(&self.prolog);
        self.declare = false;
    }

    /// The part as bytes.
    pub(in crate::write) fn bytes(&self, name: &str) -> Result<Vec<u8>, WriteError> {
        xml::to_bytes(&self.root, &self.prolog, &self.epilog, self.declare).map_err(|error| WriteError::Xml { part: name.to_owned(), error })
    }
}

/// Where the XML declaration of a part is, with the line end after it: the range of bytes to cut to leave the part with none, or `None` for a part with no declaration. The declaration
/// starts the part, after a byte order mark if there is one: `<?xml` and a white space, up to the first `?>`. One that never closes is none (nothing is cut that the end of cannot be found).
/// The scan stops at the first `?>`, so it is one pass over the part at the most.
fn declaration_span(bytes: &[u8]) -> Option<std::ops::Range<usize>> {
    let bom = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
    let rest = bytes.get(bom..)?;
    if !(rest.starts_with(b"<?xml") && rest.get(5).is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))) {
        return None;
    }
    let close = rest.windows(2).position(|w| w == b"?>")?;
    let end = bom.saturating_add(close).saturating_add(2);
    let line_end = match bytes.get(end..) {
        Some(after) if after.starts_with(b"\r\n") => 2,
        Some(after) if after.starts_with(b"\n") || after.starts_with(b"\r") => 1,
        _ => 0,
    };
    Some(bom..end.saturating_add(line_end))
}

/// The bytes of a part, or the bytes before its root, without the XML declaration and the line end after it (a byte order mark and anything else, a comment, stay): what is left when
/// [`declaration_span`] is cut. A part with no declaration is returned as it is.
fn without_declaration(bytes: &[u8]) -> Vec<u8> {
    let Some(span) = declaration_span(bytes) else { return bytes.to_vec() };
    let mut out = bytes.get(..span.start).unwrap_or_default().to_vec();
    out.extend_from_slice(bytes.get(span.end..).unwrap_or_default());
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/vsdx/src/write/trees/parts/tree/tests.rs"]
mod tests;
