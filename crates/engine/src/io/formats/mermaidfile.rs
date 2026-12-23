//! Opens and pastes Mermaid flowcharts as drawings of shapes and glued connectors.
//!
//! The reader ([`diacraft_mermaid`]) says what the text holds; here that becomes a drawing: each node an instance of a built-in master or a shape of its own outline (`figures`, `nodes`),
//! each link a connector glued to its two shapes (`links`), the whole laid out by Re-Layout Page in the direction the header asks for. What could not be kept is told on the card
//! (`words`).
//!
//! An opened flowchart is a new drawing, as a draw.io file's is: the session keeps no file and no bytes, and the drawing opens clean with nothing to undo. A file is read as Mermaid when its
//! name ends in `.mmd` or `.mermaid` and no other reader has claimed its bytes. A paste makes the same drawing, whose page it then copies from (`external/mermaid.rs`). DiaCraft writes no
//! Mermaid.

mod figures;
mod links;
mod look;
mod nodes;
pub(crate) mod words;

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Connects, Document};
use diacraft_layout::Direction as Flow;
use diacraft_mermaid::notes::class;
use diacraft_mermaid::{Direction, ErrorKind, Flowchart};

use crate::draw::relayout::STRAIGHT_BENDS_AT_LANES;
use crate::draw::{Problem, alt_text, page_mut};
use crate::drawiofile::Done;
use crate::error::{OpenProblem, Result, cannot_open};
use crate::graphpage::arrange::{Arranged, Drawn, Flowing, MARGIN, lay_out, to_margins, within, work_out};
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::{Meter, NoMemory, blank};
use crate::import::Imported;
use crate::memory::Reservation;
use crate::{HeldMemory, Session};

/// The extensions of a Mermaid file's name.
const EXTENSIONS: [&str; 2] = ["mmd", "mermaid"];

/// The longest the drawing's name is, in characters.
const NAME_CHARS: usize = 128;

/// The longest the file's name is, in characters, in a refusal.
const SHOWN_CHARS: usize = 64;

/// The space between two nodes of a rank, and between two ranks, in inches: Mermaid's 50 pixels.
const GAP: f64 = 50.0 / 96.0;

/// `ShapeRouteStyle` and `ConLineRouteExt` of the connectors: right-angle ways with their bends curved.
const ROUTES: (f64, f64) = (1.0, 2.0);

/// What is said of a drawing there is no memory for.
const NO_MEMORY: &str = "the drawing needs more memory than is left";

/// Why a text is refused.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// The text itself.
    Text(diacraft_mermaid::Error),
    NoMemory,
    /// A master the shapes come from could not be had.
    Master(Problem),
}

impl Refusal {
    /// The kind of trouble for a read made beside what `held` says: a refusal for memory when something is held is that there is not enough beside it.
    fn problem(&self, held: &HeldMemory) -> OpenProblem {
        match self {
            Refusal::Text(error) => match error.kind {
                ErrorKind::NotText | ErrorKind::OtherDiagram(_) | ErrorKind::NotAFlowchart => OpenProblem::NotAPackage,
                ErrorKind::Syntax => OpenProblem::Damaged,
                ErrorKind::TooLarge => OpenProblem::TooBig,
            },
            Refusal::NoMemory if held.total() > 0 => OpenProblem::OutOfMemory,
            Refusal::NoMemory => OpenProblem::TooBig,
            Refusal::Master(_) => OpenProblem::Unreadable,
        }
    }

    /// What the person who opens the file called `name` is told.
    fn said(&self, name: &str, held: &HeldMemory, reads: u64) -> String {
        let name = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
        let name = crate::shown(name, SHOWN_CHARS);
        match self {
            Refusal::Text(error) => match &error.kind {
                ErrorKind::OtherDiagram(word) => {
                    format!("{name} is a Mermaid {} diagram. DiaCraft opens only Mermaid flowcharts.", crate::shown(word, SHOWN_CHARS))
                }
                ErrorKind::NotText | ErrorKind::NotAFlowchart => format!("{name} is not a Mermaid flowchart: {}.", error.words),
                ErrorKind::Syntax | ErrorKind::TooLarge => format!("{name} is a Mermaid flowchart DiaCraft cannot read: {error}."),
            },
            Refusal::NoMemory if held.total() > 0 => crate::nativefile::open::memory_beside("mermaid_out_of_memory", NO_MEMORY, held, reads),
            Refusal::NoMemory => format!("{name} is a Mermaid flowchart DiaCraft cannot read: {NO_MEMORY}."),
            Refusal::Master(problem) => format!("{name} was not opened. {}", problem.message),
        }
    }

    /// What the person who pastes the text is told.
    pub(crate) fn said_of_a_paste(&self) -> String {
        let why = match self {
            Refusal::Text(error) => error.to_string(),
            Refusal::NoMemory => NO_MEMORY.to_owned(),
            Refusal::Master(problem) => problem.message.clone(),
        };
        format!("The pasted text is a Mermaid flowchart DiaCraft cannot read ({why}), so nothing was pasted.")
    }
}

impl From<Unmade> for Refusal {
    fn from(unmade: Unmade) -> Refusal {
        match unmade {
            Unmade::NoMemory => Refusal::NoMemory,
            Unmade::Master(problem) => Refusal::Master(problem),
        }
    }
}

/// Whether `name` is a Mermaid file's.
pub(crate) fn is_named(name: &str) -> bool {
    Path::new(name).extension().and_then(|end| end.to_str()).is_some_and(|end| EXTENSIONS.iter().any(|known| end.eq_ignore_ascii_case(known)))
}

/// Whether `bytes`, the file called `name`, are for this reader once every reader that knows its files by their bytes has passed on them. A package is left to the VSDX reader.
pub(crate) fn is_ours(name: &str, bytes: &[u8]) -> bool {
    is_named(name) && !crate::import::is_package(bytes)
}

/// Whether `words` are those the file called `name` is refused in here. They say what a person can mend in a text, so a window shows them as they are.
pub fn is_refusal(name: &str, words: &str) -> bool {
    let rest = words.strip_prefix(&*crate::shown(name, SHOWN_CHARS)).filter(|_| is_named(name));
    rest.is_some_and(|rest| rest.starts_with(" is a Mermaid ") || rest.starts_with(" is not a Mermaid flowchart: "))
}

/// Reads `bytes`, the file called `name`, within `reserved` bytes for the file, what is read of it and the drawing.
pub(crate) fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<(Document, Imported), Refusal> {
    let chart = diacraft_mermaid::read(bytes).map_err(Refusal::Text)?;
    let file_name = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let room = reserved.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    let (mut doc, imported) = drawing(chart, file_name, room)?;
    let stem = Path::new(file_name).file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, NAME_CHARS));
    }
    Ok((doc, imported))
}

/// The drawing of `chart`.
fn drawing(mut chart: Flowchart, file_name: &str, room: u64) -> std::result::Result<(Document, Imported), Unmade> {
    let mut notes = std::mem::take(&mut chart.notes);
    let looks = look::Looks::of(&chart.styles, &mut notes);
    let mut doc = blank(chart.nodes.is_empty())?;
    let page = doc.pages.get(0).map(|page| page.id).ok_or(NoMemory)?;
    describe(&mut doc, page, &chart)?;
    let mut meter = Meter { left: room };
    let mut given = Instances::of(&doc, page)?;
    let mut nodes = nodes::make(&mut doc, &chart, &looks, &mut given, &mut meter)?;
    let links = links::make(&chart, &looks, &mut nodes, &mut given, &mut meter)?;
    let flowing = Flowing { direction: flow(chart.direction), gaps: (GAP, GAP), routes: ROUTES, straight_bends: STRAIGHT_BENDS_AT_LANES };
    drop(chart);
    let held = page_mut(&mut doc, page).ok_or(NoMemory)?;
    nodes.shapes.into_iter().chain(links.shapes).for_each(|shape| held.push_shape(Arc::new(shape)));
    held.connects = Connects::from_vec(links.glue);
    let arranged = arrange(&mut doc, page, &flowing, &links.drawn, room)?;
    let mut imported = Imported::of_notes(file_name, &notes, arranged.refused.as_deref().map(|why| (class::LAYOUT_REFUSED, why)));
    imported.left_unrouted = arranged.left_unrouted;
    Ok((doc, imported))
}

/// Gives the page the accessible title and description of `chart` as its alt text.
fn describe(doc: &mut Document, page: u32, chart: &Flowchart) -> std::result::Result<(), Unmade> {
    if chart.title.is_some() || chart.description.is_some() {
        let at = alt_text::locate(doc, &alt_text::Target::Page(page)).map_err(Unmade::Master)?;
        alt_text::apply(doc, &at, chart.title.as_deref(), chart.description.as_deref()).map_err(Unmade::Master)?;
    }
    Ok(())
}

/// The way the ranks of a chart of `direction` follow each other.
fn flow(direction: Direction) -> Flow {
    match direction {
        Direction::TopToBottom => Flow::TopToBottom,
        Direction::BottomToTop => Flow::BottomToTop,
        Direction::LeftToRight => Flow::LeftToRight,
        Direction::RightToLeft => Flow::RightToLeft,
    }
}

/// Works every value of `page` out and lays it out, within `room` bytes for the drawing and the work. A page with nothing on it stays as it is.
fn arrange(doc: &mut Document, page: u32, flowing: &Flowing, drawn: &Drawn, room: u64) -> std::result::Result<Arranged, NoMemory> {
    if doc.page(page).is_none_or(|page| page.shapes.is_empty()) {
        return Ok(Arranged::default());
    }
    within(doc, room, |doc| {
        // The fit that follows the layout carries so many shapes and no more: a page past that stands at its margins from the start.
        to_margins(doc, page, drawn, MARGIN);
        work_out(doc, page)?;
        Some(lay_out(doc, page, flowing, drawn))
    })
}

/// Reads `bytes`, the file at `path`, and makes its drawing the session's. Any refusal is an error in words, and the session is as it was.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Done> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    let (doc, imported) = read(&bytes, path, reservation.bytes())
        .map_err(|refusal| cannot_open(cmd, refusal.problem(&held), refusal.said(path, &held, reservation.beside_reads())))?;
    drop(bytes);
    s.replace_document(cmd, doc)?;
    Ok(Done { imported, form: "text", pages: 1, bytes: size })
}

/// A Mermaid file read with no session, for the command line's `export`: `Ok(None)` for a file with another name and for a package, which the caller gives to the next reader.
///
/// # Errors
/// The words of the refusal.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    super::read_unattended(|| is_ours(name, bytes), |room| read(bytes, name, room), |refusal, held, reads| refusal.said(name, held, reads))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/tests.rs"]
mod tests;
