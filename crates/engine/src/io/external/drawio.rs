//! Pasted diagram XML: the cells another diagram editor copies as text,
//! read by the reader of its files (`diacraft_mxfile`) into a drawing of their own, finished as an opened file is (`drawiofile::finish`), and taken
//! as a copy of that drawing's first page in the shapes format of the clipboard, so that a paste brings them as it brings another drawing's.
//!
//! What is claimed ([`claim`]), what is refused and the budgets ([`limits_for`], [`MAX_DRAWIO_BYTES`], [`WORK_PER_BYTE`]) are in
//! `docs/commands/clipboard.md`. Only the first page is pasted; the others are read within the same
//! budgets and named in a note.

use diacraft_mxfile::{DrawioError, ErrorKind, Limits, Read as Drawing};

use super::Read;
use crate::drawiofile::{Imported, finish_in_room, swap_library_shapes, what_changed};

/// The most bytes of diagram XML a paste reads, as text or as HTML, encoded or not.
pub const MAX_DRAWIO_BYTES: usize = 16 * 1024 * 1024;

/// The reader's steps of work a paste may take for each byte of its text: a model costs about four a byte (`diacraft_mxfile::limits::MAX_READ_WORK`), and twice
/// that leaves room for a compressed page, whose bytes inflate to more.
const WORK_PER_BYTE: u64 = 8;

/// The fewest steps of work a paste of a short text may take.
const MIN_WORK: u64 = 1_000_000;

/// The most memory the model of a pasted diagram may hold: a quarter of what an opened file's may.
const MAX_MODEL_BYTES: u64 = diacraft_mxfile::limits::MAX_MODEL_BYTES / 4;

/// The roots of a model in their encoded form, in lower case: an encoded `<` and the name.
const ENCODED_ROOTS: [&str; 2] = ["%3cmxgraphmodel", "%3cmxfile"];

/// How a claimed text holds its model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// Percent-encoded as a URI component.
    Encoded,
    /// The XML as it is.
    Bare,
}

/// Whether `text` holds a diagram's model, and in which form. Looks at no more than the reader's sniff does.
pub(super) fn claim(text: &str) -> Option<Form> {
    let head = text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
    if ENCODED_ROOTS.iter().any(|root| starts_encoded(head, root)) {
        return Some(Form::Encoded);
    }
    match diacraft_mxfile::sniff(head.as_bytes()) {
        Some(diacraft_mxfile::Kind::Document | diacraft_mxfile::Kind::Page) => Some(Form::Bare),
        _ => None,
    }
}

/// Whether `head` begins with `root` (lower case) in either case, followed by what may follow an element's name in its encoded form: an escape (`%3E`, `%20`,
/// `%2F`, a line end) and nothing else, so that `%3CmxfileX` is not a root.
fn starts_encoded(head: &str, root: &str) -> bool {
    let Some(start) = head.get(..root.len()) else { return false };
    if !start.eq_ignore_ascii_case(root) {
        return false;
    }
    head.get(root.len()..).is_some_and(|rest| rest.starts_with('%'))
}

/// The limits of the read of a pasted model of `bytes` bytes.
pub(crate) fn limits_for(bytes: usize, model_room: u64) -> Limits {
    let own = Limits::default();
    let size = u64::try_from(bytes).unwrap_or(u64::MAX);
    let cap = u64::try_from(MAX_DRAWIO_BYTES).unwrap_or(u64::MAX);
    Limits {
        max_file_bytes: cap,
        max_page_text: own.max_page_text.min(cap.saturating_mul(2)),
        max_file_text: own.max_file_text.min(cap.saturating_mul(4)),
        max_shapes_per_page: own.max_shapes_per_page.min(crate::draw::MAX_COPY_SHAPES),
        max_read_work: size.saturating_mul(WORK_PER_BYTE).max(MIN_WORK).min(own.max_read_work),
        max_model_bytes: model_room.min(MAX_MODEL_BYTES),
        ..own
    }
}

/// Reads `text`, which [`claim`] found in `form`: `Ok(None)` when it is no diagram after all (the caller takes it as what it is), else the shapes of its first page,
/// nothing for a diagram with none, or a refusal in words that hold none of its content.
pub(super) fn read(text: &str, form: Form) -> Result<Option<Read>, String> {
    if text.len() > MAX_DRAWIO_BYTES {
        return Err(format!("the diagram is larger than the {} MiB a paste takes", MAX_DRAWIO_BYTES / (1024 * 1024)));
    }
    let decoded;
    let xml = match form {
        Form::Bare => text.trim(),
        Form::Encoded => {
            // White space around it is no part of the encoding; inside it, it is a broken one.
            decoded = diacraft_mxfile::decode::uri_decode(text.trim().as_bytes())
                .map_err(|_| "the diagram on the clipboard cannot be pasted: its encoding is broken".to_owned())?;
            decoded.as_str()
        }
    };
    let refused = |e: DrawioError| crate::text::shown(&format!("the diagram on the clipboard cannot be pasted ({}): {}", e.class, e.words), 400);
    let reservation = crate::memory::reserve_read_brief();
    let limits = limits_for(xml.len(), reservation.bytes());
    let Drawing { mut doc, mut report } = match diacraft_mxfile::read(xml.as_bytes(), &limits) {
        Ok(read) => read,
        Err(e) if e.kind == ErrorKind::NotMine => return Ok(None),
        Err(e) => return Err(refused(e)),
    };
    // The library shapes the reader marked become instances of their masters, as an opened file's do (S-R50).
    swap_library_shapes(&mut doc, &mut report, reservation.bytes());
    let finished = finish_in_room(&mut doc, &report, reservation.bytes()).map_err(refused)?;
    let mut imported = Imported::from_report("", &report, &finished);
    // Every connector a paste routes is routed: that is no news, as it is for an opened file whose bends the person saw elsewhere.
    imported.routed = 0;
    super::first_page::shapes(&doc, what_changed(&imported), "diagram").map(Some)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/external/drawio/tests.rs"]
mod tests;
