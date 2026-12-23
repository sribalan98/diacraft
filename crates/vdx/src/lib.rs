//! The legacy XML drawing format (`.vdx`, `.vsx`, `.vtx`), read into a new drawing.
//!
//! A file is one XML document: a root that holds the colours, the fonts, the styles, the masters and the pages, each with its shapes written inline. A
//! section of a sheet is an element named after it, and a cell an element named after the cell, with its value as text. [`read`] gives the same model
//! the reader of the format's successor builds, and a [`Report`] of what the drawing does not take. Nothing is written in this format, nothing a file
//! names is opened, and no macro is run.
//!
//! Every byte is hostile. The limits ([`Limits`]) are counts and bytes, taken before what they count is made.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "base64 sextets and accumulated bits are bounded, and sizes are checked against MAX_FILE_BYTES and the reader limits before the cast"
)]

pub mod report;

mod base64;
mod carried;
mod error;
mod limits;
mod ns;
mod picture;
mod properties;
mod reader;
mod sections;
mod shapes;
mod sheet;
mod styles;
mod tables;
mod text;
mod values;

pub use error::{Error, Place};
pub use limits::{Limits, MAX_FILE_BYTES};
pub use report::{Noted, Report};

use std::borrow::Cow;

use diacraft_container::xml::{ParseOptions, ParseSize, PullLimits, XmlError, XmlLimits, XmlText, parse_measured, parse_size};
use diacraft_doc::Document;
use limits::TREE_ITEM_BYTES;
use reader::Reader;

/// The bytes at the start of a file that are looked at to know the format.
const SNIFFED_BYTES: usize = 8_192;

/// A file as a drawing, with what was left out of it.
#[derive(Debug)]
pub struct Imported {
    document: Document,
    report: Report,
}

impl Imported {
    /// The drawing and the report, each on its own.
    pub fn into_parts(self) -> (Document, Report) {
        (self.document, self.report)
    }

    /// The drawing.
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// What was left out or read another way.
    pub fn report(&self) -> &Report {
        &self.report
    }
}

/// Whether `bytes` start as a document of this format, by the name and the namespace of its root. What the file is called is nothing to this.
pub fn sniff(bytes: &[u8]) -> bool {
    let head = head(bytes);
    // A head that was cut off may end inside a character, of at most four bytes: it is then read without its last ones. A whole file is read as it is.
    let most = if bytes.len() > SNIFFED_BYTES || head.len() > SNIFFED_BYTES { 3 } else { 0 };
    let text = (0..=most).find_map(|cut| XmlText::new(head.get(..head.len().checked_sub(cut)?)?).ok());
    let Some(text) = text else { return false };
    let limits =
        PullLimits { xml: XmlLimits { max_depth: 1, max_nodes: SNIFFED_BYTES, max_attr_bytes: SNIFFED_BYTES }, max_document_nodes: SNIFFED_BYTES };
    text.pull(&limits, ParseOptions::default()).is_ok_and(|(_, root)| ns::is_root(&root))
}

/// The start of `bytes` that is looked at to know the format: at most [`SNIFFED_BYTES`] of the file, with the mark a document in UTF-16 should have.
fn head(bytes: &[u8]) -> Cow<'_, [u8]> {
    marked(bytes.get(..SNIFFED_BYTES).unwrap_or(bytes))
}

/// Reads `bytes` as a new drawing within `limits`.
pub fn read(bytes: &[u8], limits: &Limits) -> Result<Imported, Error> {
    if bytes.len() > limits.input_bytes {
        return Err(Error::TooMuch { what: "bytes", most: limits.input_bytes as u64 });
    }
    let mark = missing_mark(bytes);
    // A document given a mark is UTF-16 with the file as its body: a unit of two bytes is at most three bytes of UTF-8, copied into a string of its own.
    let size = if mark.is_some() {
        let text = (bytes.len() as u64).saturating_mul(3) / 2;
        ParseSize { text_bytes: text, copy_bytes: text }
    } else {
        parse_size(bytes)
    };
    let len = (bytes.len() as u64).saturating_add(if mark.is_some() { 2 } else { 0 });
    // Beside the tree's items, a read holds the file, the text of a file in UTF-16, the strings of the tree (which hold up to twice their text while they
    // grow) and the prefixes of the elements that are open.
    let beside = len.saturating_add(size.copy_bytes).saturating_add(size.text_bytes.saturating_mul(3));
    let room = limits.memory.checked_sub(beside).ok_or(Error::NoRoom)?;
    let bytes = marked(bytes);
    let affordable = usize::try_from(room / TREE_ITEM_BYTES).unwrap_or(usize::MAX);
    let xml = XmlLimits { max_depth: limits.xml_depth, max_nodes: limits.xml_items.min(affordable), max_attr_bytes: limits.attribute_bytes };
    let (root, items) = match parse_measured(&bytes, &xml, &mut Default::default()) {
        Ok(parsed) => parsed,
        Err(XmlError::TooManyNodes { .. }) if affordable < limits.xml_items => return Err(Error::NoRoom),
        Err(error) => return Err(Error::of_xml(error, &bytes)),
    };
    if !ns::is_root(&root) {
        return Err(Error::NotLegacyXml);
    }
    let mut reader = Reader::new(limits, room);
    // The tree is paid for whole, and its parts give their share back as they are read.
    reader.sheets.take_exact((items as u64).saturating_mul(TREE_ITEM_BYTES))?;
    let document = reader.document(root)?;
    Ok(Imported { document, report: reader.notes })
}

/// `bytes` with the byte-order mark a document in UTF-16 should have: the parser takes one without a mark only behind an XML declaration.
fn marked(bytes: &[u8]) -> Cow<'_, [u8]> {
    match missing_mark(bytes) {
        Some(mark) => Cow::Owned([&mark, bytes].concat()),
        None => Cow::Borrowed(bytes),
    }
}

/// The mark that a document in UTF-16 lacks when it starts at once with its root: `<` and a zero byte, in either order, with no `?` after it.
fn missing_mark(bytes: &[u8]) -> Option<[u8; 2]> {
    match bytes.get(..4)? {
        [b'<', 0, b'?', 0] | [0, b'<', 0, b'?'] => None,
        [b'<', 0, _, _] => Some([0xFF, 0xFE]),
        [0, b'<', _, _] => Some([0xFE, 0xFF]),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/lib/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/vdx/src/lib/kani_proofs.rs"]
mod kani_proofs;
