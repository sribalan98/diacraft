//! Opening draw.io files: `file.open` reads a file by its bytes with the reader of the `diacraft-mxfile` crate, after the `.diacraft` and `.odg`
//! readers have declined it and before the VSDX reader (`cmd/file.rs`), finishes the drawing it made and makes it the session's. The rules are
//! `docs/commands/file.md` "Opening a draw.io file".
//!
//! A file the reader says is not a drawing of its kind (`NotMine`) goes on to the VSDX reader; any other refusal ends the open in words, and the
//! drawing that was open stays as it was. **The memory** the read and the finish may use is what is left of the open's reservation after the file,
//! and the finish is refused before it starts when the evaluator's estimate for the biggest page does not fit beside the model
//! (`room::Room::finish_fits`). [`finish`](mod@crate::io::formats::drawiofile::finish) routes and works out,
//! [`words`](mod@crate::io::formats::drawiofile::words) says what the open did, `library` makes library shapes instances of masters, and `paper`
//! tells a page's family of paper.

pub mod finish;
pub mod words;
pub mod written;

pub(crate) mod library;
pub(crate) mod paper;
pub(crate) mod room;

pub use finish::{Finished, finish, finish_within};
pub use library::swap_library_shapes;
pub use words::{CASES_KEPT, Imported, MAX_NOTES, Note, what_changed, words};
pub use written::Written;

use std::path::Path;
use std::sync::Arc;

use diacraft_mxfile::error::class;
use diacraft_mxfile::{DrawioError, ErrorKind, Limits, PageUnits, Read};
use diacraft_units::Unit;

use crate::error::{OpenProblem, Result, cannot_open};
use crate::memory::Reservation;
use crate::stencil::Units;
use crate::{HeldMemory, Session, shown};

/// The extensions a draw.io file's name has that are taken off to make the drawing's own name, longest first, in any case.
const NAME_ENDS: [&str; 5] = [".drawio.png", ".drawio.svg", ".drawio", ".dio", ".xml"];

/// The longest the drawing's name is, in characters.
const NAME_CHARS: usize = 128;

/// The lengths of a page sheet that the measurement units of a drawing are shown by: its size, its scale and its margins.
const PAGE_LENGTHS: [&str; 8] =
    ["PageWidth", "PageHeight", "PageScale", "DrawingScale", "PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"];

/// What the open of a file by this reader, or by the scene reader (`scenejsonfile`), was.
pub(crate) enum Outcome {
    /// The file was a drawing, and the session has it now.
    Done(Done),
    /// The file is not one of this reader's kind: the bytes, given back for the next reader.
    NotMine(Vec<u8>),
}

/// What the open of a draw.io file or a scene did, for the result `file.open` gives.
pub(crate) struct Done {
    /// What the reader and the finish said.
    pub imported: Imported,
    /// How the file stored its drawing: `plain`, `compressed`, `svg`, `png` or `page` for draw.io, `scene` or `clipboard` for a scene.
    pub form: &'static str,
    /// The pages the drawing has.
    pub pages: usize,
    /// The size of the file.
    pub bytes: usize,
}

/// Reads `bytes`, the file at `path`, as a draw.io file within `reservation`, finishes the drawing and makes it the session's. A file that is not a drawing of this reader's kind is given
/// back (`NotMine`); any other refusal is an error in words, and the session is as it was.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Outcome> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    let read = match diacraft_mxfile::read(&bytes, &limits_of(reservation, size)) {
        Ok(read) => read,
        Err(e) if e.kind == ErrorKind::NotMine => return Ok(Outcome::NotMine(bytes)),
        Err(e) => return Err(cannot_open(cmd, problem(&e, &held), refused(&e, &held, reservation.beside_reads()))),
    };
    // **In the browser, a library shape whose master's stencil has not come waits for it**: the stencil is asked for, nothing is changed, and the answer is `not_loaded`, so
    // that the window opens the file again when the file of the stencil is here. The file is kept for that: one the read took out of the engine's memory is put back. A stencil that
    // failed does not wait: its shapes stay stand-ins.
    if let Some(stencil) = library::stencils_not_loaded(&read.doc).first().copied()
        && keep_to_open_again(path, &bytes)
    {
        return Err(crate::error::not_loaded(cmd, stencil, format!("{} is not loaded yet.", crate::stencil::store::title_of(stencil))));
    }
    // A new drawing keeps no file's bytes (NP10): the file is let go before the drawing is finished and made.
    drop(bytes);
    let Read { mut doc, mut report } = read;
    show_in(&mut doc, &report.page_units, crate::template::system_units());
    let finished = finish_reserved(&mut doc, &mut report, reservation.bytes())
        .map_err(|e| cannot_open(cmd, problem(&e, &held), refused(&e, &held, reservation.beside_reads())))?;
    let file_name = Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let stem = stem_for(file_name, report.form);
    if !stem.is_empty() {
        doc.title = Arc::from(shown(stem, NAME_CHARS));
    }
    let mut imported = Imported::from_report(file_name, &report, &finished);
    crate::import::note_no_visible_pixels(&mut imported, &doc);
    let pages = doc.pages.len();
    s.replace_document(cmd, doc)?;
    Ok(Outcome::Done(Done { imported, form: report.form.as_str(), pages, bytes: size }))
}

/// Whether the file at `path` can be read again when the window opens it once more: a file on a disk can, and so can one the engine's memory holds; one the read took out of that memory
/// (the browser's file, read once) is put back as it was. `false` when it cannot be put back (no room): the open then goes on, and the shapes that waited stay stand-ins.
pub(crate) fn keep_to_open_again(path: &str, bytes: &[u8]) -> bool {
    let path = Path::new(path);
    if !crate::memfs::active() || crate::memfs::contains(path) {
        return true;
    }
    crate::memfs::put_copy(path, bytes, crate::memfs::Keep::Once).is_ok()
}

/// A draw.io file read and finished with no session, for the command line's `export` and `convert` to a picture, which draw the drawing and keep nothing: `Ok(None)` when the bytes are not
/// a drawing of this reader's kind (the caller goes on to the next reader), else the drawing and what the open of it would say (`name` is the file's name, as the person knows it). A refusal
/// is in the words `file.open` gives, which hold the class and no content. The model has the same allowance as for an open beside the borrowed file.
///
/// # Errors
/// The words of the refusal, for a file that is a draw.io file the reader will not open.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(diacraft_doc::Document, Imported)>, String> {
    let reservation = crate::memory::reserve_read();
    let live_room = reservation.bytes().saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    read_unattended_with(bytes, name, &limits_of(&reservation, bytes.len()), live_room)
        .map_err(|e| refused(&e, &HeldMemory { process: reservation.beside(), ..HeldMemory::default() }, reservation.beside_reads()))
}

fn read_unattended_with(
    bytes: &[u8],
    name: &str,
    limits: &Limits,
    live_room: u64,
) -> std::result::Result<Option<(diacraft_doc::Document, Imported)>, DrawioError> {
    // As in file.open, only a file this reader claims is subject to its size limit.
    if diacraft_mxfile::sniff(bytes).is_none() {
        return Ok(None);
    }
    match diacraft_mxfile::read(bytes, limits) {
        Ok(Read { mut doc, mut report }) => {
            show_in(&mut doc, &report.page_units, crate::template::system_units());
            let finished = finish_reserved(&mut doc, &mut report, live_room)?;
            let mut imported = Imported::from_report(name, &report, &finished);
            crate::import::note_no_visible_pixels(&mut imported, &doc);
            Ok(Some((doc, imported)))
        }
        Err(e) if e.kind == ErrorKind::NotMine => Ok(None),
        Err(e) => Err(e),
    }
}

/// The reader's own model cap applies during decoding. During the finish, the session's measure of the live model and the simultaneous
/// evaluator charges share the reservation that remains. The caller retains the old session until the finished drawing is admitted. **The library shapes the reader marked are made
/// instances of their masters first** ([`swap_library_shapes`], S-R50), within the same reservation, and `report` says what was made.
fn finish_reserved(
    doc: &mut diacraft_doc::Document,
    report: &mut diacraft_mxfile::Report,
    live_room: u64,
) -> std::result::Result<Finished, DrawioError> {
    crate::draw::links::write_page_refs(doc);
    swap_library_shapes(doc, report, live_room);
    finish_in_room(doc, report, live_room)
}

/// Finishes `doc`, which `report` describes, within `live_room`: the room's count of the live model and the evaluator's charges refuses a drawing whose finish does not fit, in the words an
/// open gives. The library shapes have been made instances of their masters before this is called, and an open has written the page references too.
pub(crate) fn finish_in_room(
    doc: &mut diacraft_doc::Document,
    report: &diacraft_mxfile::Report,
    live_room: u64,
) -> std::result::Result<Finished, DrawioError> {
    let short = || DrawioError {
        kind: ErrorKind::TooBig,
        class: class::OUT_OF_MEMORY,
        words: "the drawing needs more memory to calculate its values and route its connectors".to_owned(),
    };
    let room = room::Room::new(doc, live_room).ok_or_else(short)?;
    // A drawing whose biggest page would not be worked out beside the model is refused before any page is: the refusal the finish gives half way, without the work.
    if !room.finish_fits(doc, u64::MAX) {
        return Err(short());
    }
    let finished = room.enter(|| finish(doc, report));
    if room.accepted(doc) { Ok(finished) } else { Err(short()) }
}

/// The reader's pages are in inches, and each page takes its measurement
/// units on its own, from what `pages` says of it (the reader's entries, one a page, in the drawing's order): DiaCraft's units attribute when the file has it, else the family
/// of its paper ([`paper::paper_family`]; Millimeters or Inches, the units a new drawing has in a metric or a US region), else `region`'s, the system's measurement region, as
/// `file.new` does. The units are given as `page.units` gives them: `DrawingScale` holds the code as its unit, and the size, the scale and
/// the margins of the page sheet are shown in millimetres for a metric unit and in the reader's inches for any other. **Only what the cells are shown in changes, never a
/// value**, so the pages are as large as they were. The rulers follow `DrawingScale`'s unit.
pub(crate) fn show_in(doc: &mut diacraft_doc::Document, pages: &[PageUnits], region: Units) {
    let changed: Vec<(u32, &str, diacraft_doc::Cell)> = doc
        .pages
        .iter()
        .enumerate()
        .flat_map(|(at, page)| {
            let units = units_of_page(pages.get(at).copied().unwrap_or_default(), region);
            PAGE_LENGTHS.iter().filter_map(move |name| {
                let cell = page.sheet.cell(name)?;
                let unit = shown_unit(name, units, cell.unit.as_deref())?;
                Some((page.id, *name, cell.clone().with_unit(unit)))
            })
        })
        .collect();
    for (page, name, cell) in changed {
        if let Some(mut sheet) = doc.counted_mut(&diacraft_doc::SheetRef::Page(page)) {
            // A page that takes no cell keeps its inches, which is what it had.
            sheet.set_cell(&diacraft_doc::CellAddr::direct(name), cell).ok();
        }
    }
}

/// The units a page measures in that says `said`, in `region`.
fn units_of_page(said: PageUnits, region: Units) -> Unit {
    // The reader gives only the codes of units a page can measure in, which the engine reads as it reads a `U`.
    if let Some(code) = said.units {
        return crate::lengths::page_unit(code);
    }
    match said.paper.and_then(|(width, height)| paper::paper_family(width, height)).unwrap_or(region) {
        Units::Metric => Unit::Millimetre,
        Units::Us => Unit::InchFine,
    }
}

/// The unit the page-sheet cell `name`, shown in `held`, is to be shown in on a page that measures in `units`; `None` when it stays as it is.
fn shown_unit(name: &str, units: Unit, held: Option<&str>) -> Option<&'static str> {
    let metric = matches!(units, Unit::Millimetre | Unit::Centimetre | Unit::Metre | Unit::Kilometre);
    let wanted = match name {
        "DrawingScale" => Some(units.code()),
        _ if metric => matches!(held, Some("IN" | "IN_F")).then_some("MM"),
        // The paper side follows the units between the two forms of the inch or of the mile.
        "PageScale" => crate::lengths::tied_paper_unit(units, crate::lengths::page_unit(held.unwrap_or_default())).map(Unit::code),
        _ => None,
    };
    wanted.filter(|unit| held != Some(*unit))
}

/// The drawing's name for a file called `name`: its name less the extension that says what it is (in any case), or the name as it is.
pub(crate) fn stem_of(name: &str) -> &str {
    let lower = name.to_ascii_lowercase();
    NAME_ENDS.iter().find(|end| lower.ends_with(*end)).and_then(|end| name.get(..name.len().saturating_sub(end.len()))).unwrap_or(name)
}

/// [`stem_of`] for a file whose drawing was stored in `form`: a drawing inside an image is named without an image's type too, `.svg` or `.png`, whichever the file is called by
/// (the bytes decide what the file is, so a name may say the other).
fn stem_for(name: &str, form: diacraft_mxfile::Form) -> &str {
    let stem = stem_of(name);
    if stem != name || !matches!(form, diacraft_mxfile::Form::Svg | diacraft_mxfile::Form::Png) {
        return stem;
    }
    [".svg", ".png"]
        .iter()
        .find_map(|end| {
            let cut = name.len().checked_sub(end.len())?;
            name.get(cut..).filter(|tail| tail.eq_ignore_ascii_case(end)).and_then(|_| name.get(..cut))
        })
        .unwrap_or(name)
}

/// The limits of the read of a file of `file` bytes made under `reservation`: the memory the model may hold is what the reservation has left after the file, and never more than the
/// reader's own.
fn limits_of(reservation: &Reservation, file: usize) -> Limits {
    let own = Limits::default();
    Limits { max_model_bytes: model_room(reservation.bytes(), u64::try_from(file).unwrap_or(u64::MAX), own.max_model_bytes), ..own }
}

/// The bytes the model of a read may hold: what `reserved` leaves after the `file` it holds, and never more than the reader's own cap `own`. Integer code, small enough to prove: the
/// answer is at most `own` and at most `reserved`, it is nothing when the file is the whole reservation or more, and it never wraps.
pub(crate) fn model_room(reserved: u64, file: u64, own: u64) -> u64 {
    reserved.saturating_sub(file).min(own)
}

/// The kind of trouble a refusal of the reader is, for a read made beside `held` bytes that the process holds: a refusal for memory when something is held is that there is not enough
/// memory beside it (the file may open when nothing else is open), and not that the file is too big.
fn problem(e: &DrawioError, held: &HeldMemory) -> OpenProblem {
    if e.class == class::OUT_OF_MEMORY && held.total() > 0 {
        return OpenProblem::OutOfMemory;
    }
    match e.kind {
        // XML the reader refuses (a document type or an entity) is a file with XML the reader refuses, as `OpenProblem::Damaged` says.
        _ if e.class == class::ENTITY_REFUSED => OpenProblem::Damaged,
        ErrorKind::NotMine | ErrorKind::Refused => OpenProblem::NotAPackage,
        ErrorKind::TooBig => OpenProblem::TooBig,
        ErrorKind::Damaged => OpenProblem::Damaged,
    }
}

/// What a person is told when the file is not a drawing the reader opens: the reader's own words, which hold the class, numbers and escaped names and no content, and for a read that was
/// refused for memory beside what is held, what is held and what to do.
fn refused(e: &DrawioError, held: &HeldMemory, reads: u64) -> String {
    if e.class == class::OUT_OF_MEMORY && held.total() > 0 {
        return crate::nativefile::open::memory_beside(e.class, &e.words, held, reads);
    }
    match e.kind {
        // The reader's words are a sentence of their own: a library of shapes, a text encoding it does not read.
        ErrorKind::NotMine | ErrorKind::Refused => shown(&format!("{} ({})", e.words, e.class), 400),
        ErrorKind::TooBig => shown(&format!("this file is too big to open safely ({}): {}", e.class, e.words), 400),
        ErrorKind::Damaged => shown(&format!("this file is damaged ({}): {}", e.class, e.words), 400),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/units_tests.rs"]
mod units_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/tests.rs"]
mod tests;
