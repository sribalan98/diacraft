//! Pasted SVG becomes editable shapes: the shapes of the SVG reader (`diacraft_svg::read`),
//! taken as a copy of the shapes of a drawing of its own in the shapes format, so that a paste brings them as it brings another drawing's.
//! **An SVG whose root carries [`PAGE_PICTURE_ATTRIBUTE`] is passed over** (ours): it is the SVG of Copy Page as Picture, which is a
//! picture, so the paste takes the bitmap or the metafile beside it ([`Read::Skipped`]). An SVG that is not one, or draws nothing, lets the next format be tried. **Content with no editable mapping passes it over**
//! ([`Read::Skipped`]): the next format, such as the picture a program offers beside it, is tried, and the reader's words are said only
//! when nothing is pasted. **A broken file and one past a budget end the paste**, with the reader's words: they are never replaced by the picture beside
//! them.

use std::sync::Arc;

use diacraft_svg::read::{Limits, ReadError, read as read_svg};

use super::{Content, External, Read};

/// The attribute Copy Page as Picture puts on the root element of the SVG it offers: the SVG is a picture of a page, not shapes to edit.
pub const PAGE_PICTURE_ATTRIBUTE: &str = "data-diacraft-picture=\"page\"";

/// How far into an SVG its root element is looked for, in bytes: the root's start tag follows an XML declaration and a comment at most.
const ROOT_SCAN: usize = 4096;

/// The offset of the first `needle` in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

/// Where the root's start tag begins in `svg` (`<svg`), looked for in its first [`ROOT_SCAN`] bytes; the byte after `<svg` is a space, a `>` or a `/`.
fn root_start(svg: &[u8]) -> Option<usize> {
    let head = svg.get(..svg.len().min(ROOT_SCAN))?;
    let start = find(head, b"<svg")?;
    matches!(head.get(start.saturating_add(4)), Some(b' ' | b'\t' | b'\r' | b'\n' | b'>' | b'/')).then_some(start)
}

/// Whether `svg`'s root element carries [`PAGE_PICTURE_ATTRIBUTE`]: looked for in the root's start tag alone, within its first `ROOT_SCAN` bytes.
pub fn is_page_picture(svg: &[u8]) -> bool {
    let Some(start) = root_start(svg) else { return false };
    let Some(head) = svg.get(start..svg.len().min(ROOT_SCAN)) else { return false };
    let Some(end) = head.iter().position(|byte| *byte == b'>') else { return false };
    head.get(..end).is_some_and(|tag| find(tag, PAGE_PICTURE_ATTRIBUTE.as_bytes()).is_some())
}

/// `svg` with [`PAGE_PICTURE_ATTRIBUTE`] on its root element: `None` when it has no root element in its first `ROOT_SCAN` bytes or has the attribute already.
pub fn mark_page_picture(svg: &[u8]) -> Option<Vec<u8>> {
    if is_page_picture(svg) {
        return None;
    }
    let at = root_start(svg)?.checked_add(4)?;
    let mut out = Vec::with_capacity(svg.len().checked_add(PAGE_PICTURE_ATTRIBUTE.len() + 1)?);
    out.extend_from_slice(svg.get(..at)?);
    out.push(b' ');
    out.extend_from_slice(PAGE_PICTURE_ATTRIBUTE.as_bytes());
    out.extend_from_slice(svg.get(at..)?);
    Some(out)
}

pub(super) fn read(bytes: &[u8]) -> Result<Read, String> {
    if is_page_picture(bytes) {
        return Ok(Read::Skipped("the SVG is a picture of a page, which is pasted as its bitmap or metafile".to_owned()));
    }
    let selection = match read_svg(bytes, &Limits::default()) {
        Ok(selection) => selection,
        Err(ReadError::NotSvg | ReadError::Empty) => return Ok(Read::Nothing(None)),
        Err(why @ ReadError::Unsupported { .. }) => return Ok(Read::Skipped(format!("the SVG cannot be pasted. {why}"))),
        Err(why) => return Err(format!("the SVG cannot be pasted. {why}")),
    };
    let refused = |why: String| format!("the SVG cannot be pasted: {why}");
    let copy = crate::draw::copy_shapes(&selection.document, selection.page, &selection.ids).map_err(|problem| refused(problem.message))?;
    let fragment = copy.to_fragment().map_err(|problem| refused(problem.message))?;
    let notes = selection.notes.iter().map(|note| note.kind.words().to_owned()).collect();
    Ok(Read::Content(Box::new(External { content: Content::Shapes(Arc::from(fragment)), notes })))
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/io/external/svg/kani_proofs.rs"]
mod kani_proofs;
