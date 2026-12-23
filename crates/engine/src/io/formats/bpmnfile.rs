//! Opens a BPMN 2.0 model as a new drawing made of the BPMN masters DiaCraft ships.
//!
//! The reader ([`diacraft_bpmn`]) says what each page shows, in plain values; here that becomes a drawing. Each element is an instance of its master with the Shape Data that says its kind
//! (`rows`), each pool the structure a Pool's drop makes (`pools`), each flow a connector glued to its two ends (`links`). A page with positions is drawn where the file says, and one
//! without is laid out (`grid`, `arrange`). What could not be kept is told on the card (`words`).
//!
//! An import is a new drawing, as a draw.io file's is: the session keeps no file and no bytes, and the drawing opens clean with nothing to undo. A file is read as BPMN when its name ends in
//! `.bpmn` and no other reader has claimed its bytes. DiaCraft writes no BPMN file.

mod arrange;
mod grid;
mod links;
mod nodes;
mod pools;
mod rows;
mod upright;
pub(crate) mod words;

use std::path::Path;
use std::sync::Arc;

use diacraft_bpmn::model::Page;
use diacraft_bpmn::notes::class;
use diacraft_bpmn::{Drawing, ErrorKind, Notes};
use diacraft_doc::Document;

use crate::draw::Problem;
use crate::drawiofile::{Done, keep_to_open_again};
use crate::error::{OpenProblem, Result, cannot_open};
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::{Meter, NoMemory, arrange::within, blank};
use crate::import::Imported;
use crate::memory::Reservation;
use crate::stencil::{length, plain};
use crate::{HeldMemory, Session};

/// The longest the drawing's name is, in characters.
const NAME_CHARS: usize = 128;

/// The longest the file's name is, in characters, in a refusal.
const SHOWN_CHARS: usize = 64;

/// `DrawingSizeType` of a page whose size is its own and no paper's.
const CUSTOM_SIZE: f64 = 3.0;

/// Why the file called `name` is refused.
#[derive(Debug)]
struct Refusal {
    name: String,
    why: Why,
}

#[derive(Debug)]
enum Why {
    /// The file itself: the kind of trouble and the reason.
    File(ErrorKind, String),
    /// The stencil the shapes come from could not be had, or has not come yet.
    Master(Problem),
}

impl Refusal {
    /// The kind of trouble for a read made beside what `held` says: a refusal for memory when something is held is that there is not enough beside it.
    fn problem(&self, held: &HeldMemory) -> OpenProblem {
        match self.why {
            Why::File(ErrorKind::NotAModel, _) => OpenProblem::NotAPackage,
            Why::File(ErrorKind::NotXml | ErrorKind::DocumentType, _) => OpenProblem::Damaged,
            Why::File(ErrorKind::OutOfMemory, _) if held.total() > 0 => OpenProblem::OutOfMemory,
            Why::File(ErrorKind::OutOfMemory | ErrorKind::TooLarge, _) => OpenProblem::TooBig,
            Why::Master(_) => OpenProblem::Unreadable,
        }
    }

    /// What the person is told.
    fn said(&self, held: &HeldMemory, reads: u64) -> String {
        let Refusal { name, why } = self;
        let (kind, reason) = match why {
            Why::File(kind, reason) => (kind, reason),
            Why::Master(problem) => return format!("{name} was not opened. {}", problem.message),
        };
        match kind {
            ErrorKind::NotXml => format!("{name} is not a BPMN file DiaCraft can read: {reason}."),
            ErrorKind::DocumentType => {
                format!("{name} holds a document type or an entity declaration, which DiaCraft never reads, so it was not opened.")
            }
            ErrorKind::NotAModel => format!("{name} is not a BPMN 2.0 model: its root is not a BPMN definitions element."),
            ErrorKind::OutOfMemory if held.total() > 0 => crate::nativefile::open::memory_beside("bpmn_out_of_memory", reason, held, reads),
            ErrorKind::OutOfMemory | ErrorKind::TooLarge => format!("{name} is a BPMN model DiaCraft cannot read: {reason}."),
        }
    }
}

/// Whether `name` is a BPMN model's.
pub(crate) fn is_named(name: &str) -> bool {
    Path::new(name).extension().and_then(|end| end.to_str()).is_some_and(|end| end.eq_ignore_ascii_case("bpmn"))
}

/// Whether `bytes`, the file called `name`, are for this reader once every reader that knows its files by their bytes has passed on them. A package is left to the VSDX reader.
pub(crate) fn is_ours(name: &str, bytes: &[u8]) -> bool {
    is_named(name) && !crate::import::is_package(bytes)
}

/// Whether `words` are those the file called `name` is refused in here. They say what a person can mend in a text, so a window shows them as they are.
pub fn is_refusal(name: &str, words: &str) -> bool {
    let rest = words.strip_prefix(&*crate::shown(name, SHOWN_CHARS)).filter(|_| is_named(name));
    rest.is_some_and(|rest| {
        rest.starts_with(" is not a BPMN file DiaCraft can read: ")
            || rest.starts_with(" holds a document type or an entity declaration, ")
            || rest.starts_with(" is not a BPMN 2.0 model: ")
            || rest.starts_with(" is a BPMN model DiaCraft cannot read: ")
    })
}

/// Reads `bytes`, the file called `name`, within `reserved` bytes for the file, what is read of it and the drawing.
fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<(Document, Imported), Refusal> {
    let file_name = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let refusal = |why| Refusal { name: crate::shown(file_name, SHOWN_CHARS), why };
    let allowance = usize::try_from(reserved).unwrap_or(usize::MAX);
    let read = diacraft_bpmn::read(bytes, allowance).map_err(|error| refusal(Why::File(error.kind, crate::shown(&error.to_string(), 300))))?;
    let room = reserved.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    let (mut doc, imported) = drawing(read, file_name, room).map_err(|unmade| match unmade {
        Unmade::NoMemory => refusal(Why::File(ErrorKind::OutOfMemory, "the drawing needs more memory than is left".to_owned())),
        Unmade::Master(problem) => refusal(Why::Master(problem)),
    })?;
    let stem = Path::new(file_name).file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, NAME_CHARS));
    }
    Ok((doc, imported))
}

/// The drawing of what the reader read.
fn drawing(read: Drawing, file_name: &str, room: u64) -> std::result::Result<(Document, Imported), Unmade> {
    let Drawing { pages, mut notes } = read;
    let is_blank = pages.iter().all(|page| page.nodes.is_empty() && page.pools.is_empty() && page.links.is_empty());
    // A drawing too large is refused before one of its shapes is made.
    let mut meter = Meter { left: room };
    pages.iter().try_for_each(|page| charge(page, &grid::frames(page), &mut meter))?;
    let mut doc = blank(is_blank)?;
    let ids = name_pages(&mut doc, &pages);
    let mut meter = Meter { left: room };
    let mut built = Vec::with_capacity(pages.len());
    for (id, page) in ids.iter().zip(&pages) {
        built.push(build(&mut doc, *id, page, &mut meter, &mut notes)?);
    }
    drop(pages);
    let arranged = within(&mut doc, room, |doc| {
        let mut all = arrange::Arranged::default();
        for page in &built {
            all.add(arrange::arrange(doc, page)?);
        }
        Some(all)
    })?;
    let mut imported = Imported::of_notes(file_name, &notes, arranged.refused.as_deref().map(|why| (class::LAYOUT_REFUSED, why)));
    imported.left_unrouted = arranged.left_unrouted;
    Ok((doc, imported))
}

/// Gives the drawing a page for each of `pages`, called after its diagram when no earlier page has that name. → their `ID`s.
fn name_pages(doc: &mut Document, pages: &[Page]) -> Vec<u32> {
    let mut ids = Vec::with_capacity(pages.len());
    for (at, page) in pages.iter().enumerate() {
        let held = if at == 0 { doc.pages.get(0).map(|first| first.id) } else { doc.add_page(None).ok() };
        let Some(id) = held else { break };
        if !page.name.is_empty() && doc.page_named(&page.name, Some(id)).is_none() {
            // A name a drawing cannot hold leaves the page the one it has.
            doc.rename_page(id, &page.name).ok();
        }
        ids.push(id);
    }
    ids
}

/// Charges `meter` for all that [`build`] makes of `page` but the masters, which a drawing has once.
fn charge(page: &Page, frames: &grid::Frames, meter: &mut Meter) -> std::result::Result<(), NoMemory> {
    pools::charge(page, meter)?;
    nodes::charge(page, frames, meter)?;
    links::charge(page, meter)
}

/// Puts what `page` holds on the page `id` of `doc`.
fn build(doc: &mut Document, id: u32, page: &Page, meter: &mut Meter, notes: &mut Notes) -> std::result::Result<arrange::Built, Unmade> {
    let frames = grid::frames(page);
    if let (Some((width, height)), Some(held)) = (page.size, crate::draw::page_mut(doc, id)) {
        let sheet = Arc::make_mut(&mut held.sheet);
        put(sheet, "PageWidth", length(width));
        put(sheet, "PageHeight", length(height));
        put(sheet, "DrawingSizeType", plain(CUSTOM_SIZE));
    }
    charge(page, &frames, meter)?;
    let pools = pools::make(doc, id, page, &frames)?;
    let mut given = Instances::of(doc, id)?;
    let nodes = nodes::make(doc, id, page, &frames, &mut given, (meter, notes))?;
    let links = links::make(doc, id, page, &links::Ends { frames: &frames, pools: &pools, nodes: &nodes }, &mut given, meter)?;
    pools::join(doc, id, page, &frames, &pools, &nodes, notes);
    Ok(arrange::Built::new(id, page, &pools, nodes, links))
}

/// Reads `bytes`, the file at `path`, and makes its drawing the session's. Any refusal is an error in words, and the session is as it was.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Done> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    let (doc, imported) = match read(&bytes, path, reservation.bytes()) {
        Ok(made) => made,
        // In the browser the file waits for the stencil its shapes come from, and is opened again when that has come.
        Err(Refusal { why: Why::Master(problem), .. }) if problem.not_loaded.is_some() && keep_to_open_again(path, &bytes) => {
            return Err(problem.into_engine(cmd));
        }
        Err(refusal) => return Err(cannot_open(cmd, refusal.problem(&held), refusal.said(&held, reservation.beside_reads()))),
    };
    drop(bytes);
    let pages = doc.pages.len();
    s.replace_document(cmd, doc)?;
    Ok(Done { imported, form: "xml", pages, bytes: size })
}

/// A BPMN model read with no session, for the command line's `export`: `Ok(None)` for a file with another name and for a package, which the caller gives to the next reader.
///
/// # Errors
/// The words of the refusal.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    super::read_unattended(|| is_ours(name, bytes), |room| read(bytes, name, room), |refusal, held, reads| refusal.said(held, reads))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/tests.rs"]
mod tests;
