//! The check of a part the save made for a start tag that names an attribute twice, or declares one prefix twice.
//!
//! The check of the bytes made (`self_check`) reads back only the tags the save wrote named attributes on, which skips every `xmlns` declaration, and
//! the engine does not read a splice's file again. So the writer looks at every part it made, before the file is put together: each start tag names
//! each attribute once, by the name as written, which is how an XML reader refuses a repeat (a declaration is an attribute of its tag). A part that
//! fails is refused in words that name the part and what is repeated, and no file is made. It resolves no namespace: two prefixes bound to one
//! namespace are `check_tag`'s to find.
//!
//! It costs one pass over each part the save changed and a sort of each tag's attribute names; the bytes are counted apart
//! ([`WriteWork::checked_name_bytes`]) and held to [`Limits::max_write_bytes`] on their own.

use diacraft_container::Work;
use diacraft_container::limits::XML_DEPTH_CEILING;
use diacraft_container::xml::ParseOptions;
use diacraft_container::xml_scan::{AttrSpan, ScanError, TagKind, is_utf16, scan_tags_with, tag_attributes};

use super::super::{WriteError, WriteWork, too_much_memory};
use crate::limits::Limits;

/// What the visit of a tag found.
enum Found {
    /// The tag at this byte names an attribute twice (`declaration`: the name is a namespace declaration).
    Repeat { at: usize, declaration: bool },
    /// The attributes of the tag at this byte could not be found.
    Unreadable(usize),
    /// The names of a tag could not be kept for want of memory.
    Memory,
}

/// Refuses the part `bytes`, called `name` in the words of the refusal, when a start tag of it names an attribute twice (a namespace declaration is one). A part in UTF-16 is left
/// alone: its tags cannot be scanned (the container's scan refuses it), no save splices into one and the writer makes none.
pub(crate) fn check_part(name: &str, bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    if is_utf16(bytes) {
        return Ok(());
    }
    let next = work.checked_name_bytes.saturating_add(bytes.len() as u64);
    if next > limits.max_write_bytes {
        return Err(WriteError::Limit { what: "bytes of parts checked for an attribute named twice", max: limits.max_write_bytes });
    }
    work.checked_name_bytes = next;
    let mut spans: Vec<AttrSpan> = Vec::new();
    let mut names: Vec<&[u8]> = Vec::new();
    let mut container = Work::default();
    // What a part the writer makes may hold, which the container's defaults are narrower than: a manifest of an old OpenDocument writer starts with a document type declaration that holds an
    // external id and nothing else (the reader and the manifest's own edit read it), and the document file of DiaCraft holds shapes nested to the model's cap (at most 407 elements,
    // `ext::docfile::parse_limits`). The scan keeps its own stack, so the depth costs no recursion: it is read at the container's ceiling, the deepest the container reads at all.
    let mut xml = limits.container.xml.clone();
    xml.max_depth = xml.max_depth.max(XML_DEPTH_CEILING);
    let options = ParseOptions { allow_external_doctype: true, ..ParseOptions::default() };
    let result = scan_tags_with(bytes, &xml, options, &mut container, |tag| {
        if tag.kind == TagKind::Close {
            return Ok(());
        }
        spans.clear();
        if tag_attributes(bytes, tag.start, tag.end, &mut spans).is_none() {
            return Err(Found::Unreadable(tag.start));
        }
        // A tag with fewer than two attributes cannot repeat one.
        if spans.len() < 2 {
            return Ok(());
        }
        names.clear();
        names.try_reserve(spans.len()).map_err(|_| Found::Memory)?;
        names.extend(spans.iter().map(|a| bytes.get(a.name.0..a.name.1).unwrap_or_default()));
        names.sort_unstable();
        match names.windows(2).find_map(|pair| match pair {
            [a, b] if a == b => Some(*a),
            _ => None,
        }) {
            Some(twice) => Err(Found::Repeat { at: tag.start, declaration: twice == b"xmlns" || twice.starts_with(b"xmlns:") }),
            None => Ok(()),
        }
    });
    match result {
        Ok(()) => Ok(()),
        Err(ScanError::Visit(Found::Repeat { at, declaration })) => Err(WriteError::SelfCheck(format!(
            "{name} has an element (at byte {at}) that {} twice",
            if declaration { "declares one namespace prefix" } else { "names one attribute" }
        ))),
        Err(ScanError::Visit(Found::Unreadable(at))) => {
            Err(WriteError::SelfCheck(format!("a start tag of {name} (at byte {at}) does not read as one")))
        }
        Err(ScanError::Visit(Found::Memory)) => Err(too_much_memory(limits)),
        Err(ScanError::Xml(e)) => Err(WriteError::SelfCheck(format!("{name} does not scan: {e}"))),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/splice/unique/tests.rs"]
mod tests;
