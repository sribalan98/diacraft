//! The flat drawing, `.fodg`: one XML document in place of a package.
//!
//! A flat drawing's root is `office:document`, and its children come in the order: `office:meta`, `office:settings`, `office:scripts`,
//! `office:font-face-decls`, `office:styles`, `office:automatic-styles`, `office:master-styles`, `office:body`. This module tells a flat file from a
//! package by its first bytes ([`Form::of`]) and a flat drawing by its root ([`head()`]), and names the eight children ([`Child`]); the reader
//! (`read/document/flat.rs`) and the writer (`write/splice/package/flat.rs`) are built on it. **Telling one by its first bytes**: after an
//! optional UTF-8 byte-order mark, white space, an XML declaration, comments and processing instructions, the first start tag must begin and end
//! within the first [`HEAD_BYTES`] and name `document` in the office namespace by its URI, whatever its prefix (it may declare the namespace itself).
//! A DOCTYPE before it, a file in UTF-16, or no such tag gives nothing; no byte past [`HEAD_BYTES`] is read, so the scan's cost does not depend on
//! the file.
mod child;
mod claim;
mod form;
mod head;

pub use form::Form;

use crate::ns::OFFICE;
use crate::package::unescape;
pub(crate) use child::Child;
pub(crate) use claim::Claim;
use diacraft_container::xml_scan::{AttrSpan, tag_attributes};
pub(crate) use head::Head;

/// How far into a file the first start tag may begin and end for the file to be told as a flat drawing.
pub const HEAD_BYTES: usize = 64 * 1024;

/// The end of the start tag that begins at `at` (after its `>`), within the first [`HEAD_BYTES`]: a `>` inside a quoted value does not end it.
fn tag_end(bytes: &[u8], at: usize) -> Option<usize> {
    let mut quote: Option<u8> = None;
    let mut i = at;
    while i < HEAD_BYTES {
        let b = *bytes.get(i)?;
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Some(i + 1),
            None => {}
        }
        i += 1;
    }
    None
}

/// The index just after the first occurrence of `needle` at or after `from`, within the first [`HEAD_BYTES`].
fn after(bytes: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    let window = bytes.get(from..HEAD_BYTES.min(bytes.len()))?;
    let found = window.windows(needle.len()).position(|w| w == needle)?;
    Some(from + found + needle.len())
}

/// The root of the flat drawing in `bytes` by the rule, or `None`: see the module documentation.
pub(crate) fn head(bytes: &[u8]) -> Option<Head> {
    if diacraft_container::xml_scan::is_utf16(bytes) {
        return None;
    }
    let mut at = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
    let start = loop {
        // The first byte that is no white space, within the head: none there is no root in it.
        let window = bytes.get(at..HEAD_BYTES.min(bytes.len()))?;
        let skipped = window.iter().position(|b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n'))?;
        at += skipped;
        let rest = window.get(skipped..)?;
        if rest.starts_with(b"<?") {
            at = after(bytes, at + 2, b"?>")?;
        } else if rest.starts_with(b"<!--") {
            at = after(bytes, at + 4, b"-->")?;
        } else if rest.starts_with(b"<!") {
            // A DOCTYPE, or anything else that is no start tag: not told.
            return None;
        } else if rest.first() == Some(&b'<') && rest.get(1).is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_' || *b == b':') {
            break at;
        } else {
            return None;
        }
    };
    let end = tag_end(bytes, start)?;
    let mut spans: Vec<AttrSpan> = Vec::new();
    tag_attributes(bytes, start, end, &mut spans)?;
    let name_end = bytes.get(start + 1..end)?.iter().position(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n' | b'/' | b'>'))? + start + 1;
    let name = std::str::from_utf8(bytes.get(start + 1..name_end)?).ok()?.to_owned();
    let mut declarations: Vec<(String, String)> = Vec::new();
    for a in &spans {
        let key = std::str::from_utf8(bytes.get(a.name.0..a.name.1)?).ok()?;
        let prefix = if key == "xmlns" { Some("") } else { key.strip_prefix("xmlns:") };
        if let Some(prefix) = prefix {
            declarations.push((prefix.to_owned(), unescape(bytes.get(a.value.0..a.value.1)?)));
        }
    }
    let uri_of = |prefix: &str| declarations.iter().rev().find(|(p, _)| p == prefix).map(|(_, u)| u.as_str());
    let (prefix, local) = name.split_once(':').unwrap_or(("", name.as_str()));
    if local != "document" || uri_of(prefix) != Some(OFFICE) {
        return None;
    }
    let attr_prefix = declarations.iter().filter(|(p, u)| !p.is_empty() && u == OFFICE).map(|(p, _)| p.clone()).min();
    // `office:mimetype`: an attribute whose prefix is bound to the office namespace here.
    let mut mimetype = None;
    for a in &spans {
        let key = std::str::from_utf8(bytes.get(a.name.0..a.name.1)?).ok()?;
        if let Some((p, "mimetype")) = key.split_once(':')
            && p != "xmlns"
            && uri_of(p) == Some(OFFICE)
        {
            mimetype = Some(a);
            break;
        }
    }
    let value = mimetype.map(|a| unescape(bytes.get(a.value.0..a.value.1).unwrap_or_default()));
    let claim = Claim::of(value.as_deref());
    Some(Head { claim, tag: (start, end), mimetype: mimetype.map(|a| a.value), name, attr_prefix, declarations })
}

/// The checksum a save puts on the flat document it made, to tell later that an index goes with the bytes (`ShapeIndex`'s fingerprint): the low 32 bits of a hash
/// of the whole document, and its length. **It is a check against an index of other bytes being used by mistake, and no identity of the document**: two different
/// documents of one length share it about once in four billion, the hash is the standard library's default (not kept stable between Rust releases, so an index made
/// by one build is not promised good for another), and nothing here is made to hold against bytes made to collide. A save that is given an index that does not go
/// with its bytes is refused (`write_mismatch`) only when the two differ in this checksum.
pub(crate) fn fingerprint(bytes: &[u8]) -> (u32, u64) {
    use std::hash::Hasher;
    let mut hasher = std::hash::DefaultHasher::new();
    hasher.write(bytes);
    // The low 32 bits of a 64-bit hash, as the package's checksum is 32 bits.
    ((hasher.finish() & 0xFFFF_FFFF) as u32, bytes.len() as u64)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/package/flat/tests.rs"]
mod tests;
