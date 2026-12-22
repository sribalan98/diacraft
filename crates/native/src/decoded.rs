//! What a read (or a write) remembers of the package it made a model from, so that the next write can copy what did not change (the
//! public spec's 2.9).
//!
//! **A save that changed nothing writes the file it read, and one that changed a page rewrites that page's part and no other.** For each
//! page and master the write needs the very `Arc` the model held for it when the file was read or written, the entry that held it (its
//! name, size and checksum, as the reader verified them), and the `Arc` of the bytes of each blob its part names. A part is copied only
//! when its `Arc` is still the one decoded and every blob it names is the very allocation it was: blobs are numbered by first use, so
//! adding a picture to page 1 renumbers the pictures, and a page 3 copied as it is would show the wrong one. A stamp or a size is never
//! trusted for this, since a 64-bit hash is easy to collide on purpose. A [`Decoded`] is cheap to hold, and is only ever given back to
//! [`write`](crate::write) beside the bytes it was made from.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::{El, Node, XmlText};
use diacraft_doc::{Master, Page};
use diacraft_sheetxml::model::Stamp;

/// The most distinct blob numbers one part may be remembered as naming: a package's most entries. A part that names more is never copied as it is.
const MAX_NAMED: usize = diacraft_container::limits::MAX_PARTS;

/// One entry of a package as its archive states it, and as a read verified it (the size is what inflated, and the checksum is the bytes').
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntryRecord {
    pub name: String,
    pub crc: u32,
    pub size: u64,
}

/// What a part's bytes are, as the three numbers a write compares them by: the stamp of the bytes, their length and their CRC-32 (a checksum is made to collide on purpose, and a stamp over
/// the same bytes does not collide with it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Print {
    pub stamp: Stamp,
    pub size: u64,
    pub crc: u32,
}

/// A page or a master part: the model object as decoded, the entry that held it, and the numbers of the blobs its part names.
#[derive(Clone, Debug)]
pub(crate) struct PartRecord<T> {
    pub id: u32,
    pub entry: EntryRecord,
    pub object: Arc<T>,
    /// The blob numbers the part's elements name, sorted and without repeats; `None` when the part names more than a package has blobs (nothing is then copied).
    pub blobs: Option<Vec<u32>>,
}

/// A blob as read or written: the entry that held it and the allocation its bytes are held in.
#[derive(Clone, Debug)]
pub(crate) struct BlobRecord {
    pub entry: EntryRecord,
    pub bytes: Arc<[u8]>,
}

/// A part of a role this version does not know: kept by its name, the entry that held it and the allocation of its bytes.
#[derive(Clone, Debug)]
pub(crate) struct ExtraRecord {
    pub entry: EntryRecord,
    pub bytes: Arc<[u8]>,
}

/// What was read or written of a package, for the next write to copy from. The module documentation of `crates/native/src/decoded.rs` says why.
#[derive(Clone, Debug, Default)]
pub struct Decoded {
    pub(crate) document: Option<EntryRecord>,
    /// The stamp of the document part's bytes (3.17), taken beside its checksum: a write copies the preview only when both are what they were.
    pub(crate) document_stamp: Option<Stamp>,
    pub(crate) pages: Vec<PartRecord<Page>>,
    pub(crate) masters: Vec<PartRecord<Master>>,
    pub(crate) blobs: HashMap<u32, BlobRecord>,
    pub(crate) extras: Vec<ExtraRecord>,
    pub(crate) preview: Option<EntryRecord>,
}

/// What an `=` of a text is to the scan of [`blobs_named_bytes`].
enum Equals<'t> {
    /// An attribute the scan asks about, with its quoted value, and where the scan goes on (the closing quote).
    Field { name: &'t [u8], value: &'t [u8], next: usize },
    /// Any other `=`.
    Other,
    /// An attribute the scan asks about whose value is not closed.
    Unclosed,
}

impl Decoded {
    /// How many page parts are remembered.
    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    /// How many master parts are remembered.
    pub fn masters(&self) -> usize {
        self.masters.len()
    }

    /// How many blobs are remembered: those a part of the package named and whose bytes were found.
    pub fn blobs(&self) -> usize {
        self.blobs.len()
    }

    /// How many parts of an unknown role are remembered.
    pub fn extras(&self) -> usize {
        self.extras.len()
    }

    /// Whether the package remembered holds a preview picture: a write that has none to give copies this one when the model is as it was, and writes none when the package had none (the
    /// engine asks, to make a picture for a package that has none to copy).
    pub fn has_preview(&self) -> bool {
        self.preview.is_some()
    }
}

/// The numbers of the blobs a part's **bytes** name, as [`blobs_named`] says them of its tree, **found by a scan of the text and not a parse of it** (a page part is read as a stream of
/// its children, and no tree of it is ever made): every attribute named `blob`, wherever it stands, sorted and without repeats. **It reads more than it must, and never less:**
/// a text that holds ` blob="7"` (in a comment, a value or an element's text) is counted as an attribute, a value that is no number is `None` (the part is not copied as it is),
/// and an attribute named `blob` is found whatever the whitespace around its `=` and whichever quote it uses. **The decoder reads a field in two forms more** (3.1): the
/// attribute `blob-b64`, and a child `s` whose attribute `n` is `blob`. A text that holds either (an attribute of that name, or an `n` whose value is `blob` or holds an entity,
/// which could spell it) is `None` too: this scan cannot say which numbers it names, so the part is written again and copied never. The text is the decoded one, so a part in UTF-16 is scanned as
/// the text it is. `None` when the bytes are no text, or the part names more than a package has blobs.
pub(crate) fn blobs_named_bytes(bytes: &[u8]) -> Option<Vec<u32>> {
    let text = XmlText::new(bytes).ok()?;
    let text = text.as_str().as_bytes();
    let mut named: Vec<u32> = Vec::new();
    let mut from = 0usize;
    while let Some(found) = text.get(from..)?.iter().position(|b| *b == b'=') {
        let equals = from + found;
        from = equals + 1;
        let (name, value, next) = match attribute_before(text, equals) {
            Equals::Field { name, value, next } => (name, value, next),
            Equals::Other => continue,
            Equals::Unclosed => return None,
        };
        match name {
            b"blob" => named.push(std::str::from_utf8(value).ok()?.parse::<u32>().ok()?),
            b"blob-b64" => return None,
            b"n" if value == b"blob" || value.contains(&b'&') => return None,
            _ => continue,
        }
        if named.len() > 4 * MAX_NAMED {
            named.sort_unstable();
            named.dedup();
            if named.len() > MAX_NAMED {
                return None;
            }
        }
        from = next;
    }
    named.sort_unstable();
    named.dedup();
    (named.len() <= MAX_NAMED).then_some(named)
}

/// The attribute whose `=` stands at `equals` in `text` when it is one this scan asks about (`blob`, `blob-b64` or `n`, after whitespace, with a quoted value): its name, its
/// value and where the scan goes on; [`Equals::Other`] for any other `=`; and [`Equals::Unclosed`] for **a value that is not closed** (the part is no part to copy: the caller's scan ends).
fn attribute_before(text: &[u8], equals: usize) -> Equals<'_> {
    let mut end = equals;
    while end > 0 && text.get(end - 1).is_some_and(u8::is_ascii_whitespace) {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && text.get(start - 1).is_some_and(|b| !b.is_ascii_whitespace() && !matches!(*b, b'=' | b'"' | b'\'' | b'<' | b'>' | b'/')) {
        start -= 1;
    }
    // An attribute's name stands after whitespace.
    if start == end || start == 0 || !text.get(start - 1).is_some_and(u8::is_ascii_whitespace) {
        return Equals::Other;
    }
    let Some(name) = text.get(start..end).filter(|name| matches!(*name, b"blob" | b"blob-b64" | b"n")) else { return Equals::Other };
    let mut at = equals + 1;
    while text.get(at).is_some_and(u8::is_ascii_whitespace) {
        at += 1;
    }
    // No quote: no value, and no attribute.
    let Some(&quote) = text.get(at).filter(|q| **q == b'"' || **q == b'\'') else { return Equals::Other };
    let rest = text.get(at + 1..).unwrap_or_default();
    match rest.iter().position(|b| *b == quote).and_then(|close| Some((rest.get(..close)?, at + 1 + close))) {
        Some((value, next)) => Equals::Field { name, value, next },
        None => Equals::Unclosed,
    }
}

/// The items of a tree as the XML reader counts them: each element, attribute, text, comment and instruction.
pub(crate) fn items_of(tree: &El) -> u64 {
    let mut total = 0u64;
    let mut stack: Vec<&El> = vec![tree];
    while let Some(el) = stack.pop() {
        total = total.saturating_add(1).saturating_add(u64::try_from(el.attrs.len()).unwrap_or(u64::MAX));
        for node in &el.children {
            match node {
                Node::El(child) => stack.push(child),
                _ => total = total.saturating_add(1),
            }
        }
    }
    total
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/native/src/decoded/tests.rs"]
mod tests;
