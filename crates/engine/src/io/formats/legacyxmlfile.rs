//! Opening a legacy XML drawing, stencil or template: a new drawing, or a new stencil, with no file.
//!
//! The content decides that a file is this format, and the name then says which of the three it is: a `.vsx` opens as a stencil, any other name
//! as a drawing. Like every import it keeps no file and no bytes, opens clean with nothing to undo, and answers `imported`, which `words` says.
//! DiaCraft writes none of the three types, so a save asks for a name and offers its own types and the VSDX ones.

pub(crate) mod words;

use std::path::Path;

use diacraft_calc::{Budget, Scope, commit_in};
use diacraft_doc::Document;
use diacraft_vdx::{Error, Limits};

use crate::drawiofile::room::Room;
use crate::error::{OpenProblem, Result, cannot_open};
use crate::import::Imported;
use crate::memory::Reservation;
use crate::{HeldMemory, Session, shown};

/// What the refusal of a damaged file starts with. The words after it say what is wrong and where: the line and the column.
pub const DAMAGED: &str = "this legacy XML drawing cannot be read: ";

/// What the refusal of a file that holds no XML says, when the file is named as one of the three types and no reader took it.
pub const NO_XML: &str = "this is not a legacy XML drawing: the file holds no XML";

/// The extensions of the format, the stencil's second.
const EXTENSIONS: [&str; 3] = ["vdx", STENCIL, "vtx"];

/// The extension of a stencil.
const STENCIL: &str = "vsx";

/// What the open of a file did.
pub(crate) struct Opened {
    pub imported: Imported,
    /// The type by the name: `vdx`, `vsx` or `vtx`, and `vdx` for a file of any other name.
    pub variant: &'static str,
    pub pages: usize,
    pub bytes: usize,
}

impl Opened {
    pub(crate) fn is_stencil(&self) -> bool {
        self.variant == STENCIL
    }
}

/// Whether the file called `name` is this reader's: its root says so, or it is named as one of the three types and is XML. Such a file gets this reader's
/// refusal, which says what is wrong with it.
pub(crate) fn is_ours(name: &Path, bytes: &[u8]) -> bool {
    diacraft_vdx::sniff(bytes) || (extension_of(name).is_some() && starts_as_xml(bytes))
}

/// Whether the file called `name` is named as one of the three types.
pub(crate) fn is_named(name: &str) -> bool {
    extension_of(Path::new(name)).is_some()
}

/// The one of the three extensions `name` has, in any case.
fn extension_of(name: &Path) -> Option<&'static str> {
    let extension = name.extension()?.to_str()?;
    EXTENSIONS.into_iter().find(|known| extension.eq_ignore_ascii_case(known))
}

/// The words that refuse a file named as one of the three types, with the extension `extension`, when the package reader found no archive in it
/// (`class` is the reader's class word, `not_zip`). Every reader that could take the file by its content has said no by then, and a file that starts as XML
/// never reaches the package reader, so the file holds no XML and the words say so.
pub fn no_xml_words(class: &str, extension: Option<&str>) -> Option<&'static str> {
    let named = extension.is_some_and(|extension| EXTENSIONS.into_iter().any(|known| extension.eq_ignore_ascii_case(known)));
    (class == "not_zip" && named).then_some(NO_XML)
}

/// The type of a file of this format by its name: a file of any other name is a drawing.
pub fn variant_of(name: &str) -> &'static str {
    extension_of(Path::new(name)).unwrap_or("vdx")
}

/// Whether the first byte that is no blank, after any mark, is a `<`.
fn starts_as_xml(bytes: &[u8]) -> bool {
    let head = [&[0xEF, 0xBB, 0xBF][..], &[0xFF, 0xFE], &[0xFE, 0xFF]].iter().find_map(|mark| bytes.strip_prefix(*mark)).unwrap_or(bytes);
    head.iter().find(|byte| !byte.is_ascii_whitespace() && **byte != 0) == Some(&b'<')
}

/// Reads `bytes`, the file at `path`, within `reservation` and makes it the session's. The session is as it was when the file is refused.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Opened> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    let (doc, imported) = read(bytes, Path::new(path), reservation.bytes())
        .map_err(|error| cannot_open(cmd, problem(&error, &held), refused(&error, &held, reservation.beside_reads())))?;
    let opened = Opened { imported, variant: variant_of(path), pages: doc.pages.len(), bytes: size };
    s.replace_document(cmd, doc)?;
    if opened.is_stencil() {
        s.be_an_untitled_stencil();
    }
    Ok(opened)
}

/// A file read and worked out with no session, for a command that draws it and keeps nothing: `Ok(None)` when it is not this reader's.
///
/// # Errors
/// The words of the refusal, which hold no content of the file.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    if !is_ours(Path::new(name), bytes) {
        return Ok(None);
    }
    let reservation = crate::memory::reserve_read();
    let held = HeldMemory { process: reservation.beside(), ..HeldMemory::default() };
    read(bytes, Path::new(name), reservation.bytes()).map(Some).map_err(|error| refused(&error, &held, reservation.beside_reads()))
}

/// The drawing in `bytes`, worked out, and what its open tells. A file that is given is let go once it is read.
fn read(bytes: impl AsRef<[u8]>, name: &Path, memory: u64) -> std::result::Result<(Document, Imported), Error> {
    let limits = Limits { memory, ..Limits::default() };
    let read = diacraft_vdx::read(bytes.as_ref(), &limits)?;
    drop(bytes);
    let (mut doc, report) = read.into_parts();
    work_out(&mut doc, memory)?;
    let name = name.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let mut imported = words::from_report(name, &report);
    crate::import::note_no_visible_pixels(&mut imported, &doc);
    Ok((doc, imported))
}

/// Works out every page once, as any import is: the values in the file may be of another program's making. The pages share the steps of one edit, and a page
/// past them keeps the values of the file.
fn work_out(doc: &mut Document, memory: u64) -> std::result::Result<(), Error> {
    let room = Room::new(doc, memory).ok_or(Error::NoRoom)?;
    let pages: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
    let mut steps = Budget::DEFAULT_STEPS;
    for page in pages {
        let budget = Budget { steps, bytes: Budget::DEFAULT_BYTES };
        let done = room.enter(|| commit_in(doc, &budget, crate::measure::eval_options(), Scope::Page(page)));
        steps = steps.saturating_sub(done.stats.steps);
        if done.budget_exhausted || done.memory_exhausted {
            break;
        }
    }
    if room.accepted(doc) { Ok(()) } else { Err(Error::NoRoom) }
}

/// The kind of trouble a refusal is. One for memory beside what is held is no fault of the file.
fn problem(error: &Error, held: &HeldMemory) -> OpenProblem {
    match error {
        Error::NoRoom if held.total() > 0 => OpenProblem::OutOfMemory,
        Error::NotLegacyXml => OpenProblem::NotAPackage,
        Error::NoRoom | Error::TooMuch { .. } | Error::Model(_) => OpenProblem::TooBig,
        Error::Xml { .. } => OpenProblem::Damaged,
    }
}

/// What a person or a program is told of a refusal.
fn refused(error: &Error, held: &HeldMemory, reads: u64) -> String {
    let words = error.to_string();
    match problem(error, held) {
        OpenProblem::OutOfMemory => crate::nativefile::open::memory_beside("too_much_memory", &words, held, reads),
        OpenProblem::TooBig => shown(&format!("this file is too big to open safely: {words}"), 400),
        OpenProblem::Damaged => shown(&format!("{DAMAGED}{words}"), 400),
        _ => shown(&words, 400),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/legacyxmlfile/tests.rs"]
mod tests;
