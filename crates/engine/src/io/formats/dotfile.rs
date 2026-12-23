//! Opens a DOT graph as a new drawing of shapes and glued connectors.
//!
//! The reader ([`diacraft_dot`]) says what the file holds and what its attributes mean; here that becomes a drawing: each node a shape (`nodes`), each edge a connector glued to its two
//! shapes (`edges`), the whole placed as the file's layout says or laid out by Re-Layout Page (`arrange`). What could not be kept is told on the card (`words`).
//!
//! An import is a new drawing, as a draw.io file's is: the session keeps no file and no bytes, and the drawing opens clean with nothing to undo. A file is read as DOT when its name ends in
//! `.dot` or `.gv` and no other reader has claimed its bytes.

mod arrange;
mod edges;
mod look;
mod loop_ends;
mod nodes;
mod path;
pub(crate) mod words;

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Connects, Document};
use diacraft_dot::look::GraphLook;
use diacraft_dot::notes::class;
use diacraft_dot::{ErrorKind, Graph, Notes};

use crate::Session;
use crate::drawiofile::Done;
use crate::error::{Result, cannot_open};
use crate::graphpage::arrange::Drawn;
use crate::graphpage::lettering::faces;
use crate::graphpage::refusal::{Refusal, Trouble};
use crate::graphpage::{Meter, NoMemory, blank};
use crate::import::Imported;
use crate::memory::Reservation;

/// The extensions of a DOT file's name.
const EXTENSIONS: [&str; 2] = ["dot", "gv"];

/// The longest the drawing's name is, in characters.
const NAME_CHARS: usize = 128;

/// The class of a refusal for memory.
const OUT_OF_MEMORY: &str = "dot_out_of_memory";

/// Whether `name` is a DOT file's.
pub(crate) fn is_named(name: &str) -> bool {
    Path::new(name).extension().and_then(|end| end.to_str()).is_some_and(|end| EXTENSIONS.iter().any(|known| end.eq_ignore_ascii_case(known)))
}

/// Whether `bytes`, the file called `name`, are for this reader once every reader that knows its files by their bytes has passed on them. A package is left to the VSDX reader.
pub(crate) fn is_ours(name: &str, bytes: &[u8]) -> bool {
    is_named(name) && !crate::import::is_package(bytes)
}

/// The refusal of a file the reader would not read.
fn refusal(error: &diacraft_dot::Error) -> Refusal {
    let (trouble, class) = match error.kind {
        ErrorKind::NotDot => (Trouble::NotOurs, "dot_not_a_graph"),
        ErrorKind::Syntax => (Trouble::Damaged, "dot_syntax"),
        ErrorKind::TooLarge => (Trouble::TooLarge, "dot_too_large"),
        ErrorKind::OutOfMemory => (Trouble::Memory, OUT_OF_MEMORY),
    };
    Refusal { trouble, class, words: error.to_string() }
}

/// Whether `words` are those the file called `name` is refused in here. They say what a person can mend in a text, so a window shows them as they are.
pub fn is_refusal(name: &str, words: &str) -> bool {
    if !is_named(name) {
        return false;
    }
    words.starts_with("this graph cannot be read (dot_syntax): ")
        || words.starts_with("this graph is too big to open safely (dot_too_large): ")
        || words.starts_with("this graph is too big to open safely (dot_out_of_memory): ")
        || words.ends_with(" (dot_not_a_graph)")
}

/// Reads `bytes`, the file called `name`, within `reserved` bytes for the file, what is read of it and the drawing.
fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<(Document, Imported), Refusal> {
    let allowance = usize::try_from(reserved).unwrap_or(usize::MAX);
    let graph = diacraft_dot::read(bytes, allowance).map_err(|error| refusal(&error))?;
    let file_name = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let room = reserved.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    let (mut doc, imported) = drawing(graph, file_name, room).map_err(|NoMemory| Refusal::memory(OUT_OF_MEMORY))?;
    let stem = Path::new(file_name).file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, NAME_CHARS));
    }
    Ok((doc, imported))
}

/// The drawing of `graph`.
fn drawing(mut graph: Graph, file_name: &str, room: u64) -> std::result::Result<(Document, Imported), NoMemory> {
    let mut notes: Notes = std::mem::take(&mut graph.notes);
    let look = GraphLook::read(&graph, &mut notes);
    let mut doc = blank(graph.nodes.is_empty())?;
    let mut meter = Meter { left: room };
    let mut nodes = nodes::make(&graph, &look, &mut meter, &mut notes)?;
    let edges = edges::make(&graph, &look, &mut nodes, &mut meter, &mut notes)?;
    drop(graph);
    let bundles = edges.bundles.into_values().filter(|bundle| bundle.len() > 1).collect();
    let drawn = Drawn { unrouted: edges.unrouted, texts: edges.texts, bundles, names: edges.names };
    doc.fonts = faces(nodes.families, edges.families);
    if let Some(page) = doc.pages.get_mut(0).map(Arc::make_mut) {
        nodes.shapes.into_iter().chain(edges.shapes).for_each(|shape| page.push_shape(Arc::new(shape)));
        page.connects = Connects::from_vec(edges.glue);
    }
    let arranged = arrange::arrange(&mut doc, &look, &drawn, room)?;
    let mut imported = Imported::of_notes(file_name, &notes, arranged.refused.as_deref().map(|why| (class::LAYOUT_REFUSED, why)));
    imported.left_unrouted = arranged.left_unrouted;
    Ok((doc, imported))
}

/// Reads `bytes`, the file at `path`, and makes its drawing the session's. Any refusal is an error in words, and the session is as it was.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Done> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    let (doc, imported) = read(&bytes, path, reservation.bytes())
        .map_err(|refusal| cannot_open(cmd, refusal.problem(&held), refusal.said(&held, reservation.beside_reads())))?;
    drop(bytes);
    s.replace_document(cmd, doc)?;
    Ok(Done { imported, form: "text", pages: 1, bytes: size })
}

/// A DOT file read with no session, for the command line's `export`: `Ok(None)` for a file with another name and for a package, which the caller gives to the next reader.
///
/// # Errors
/// The words of the refusal.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    super::read_unattended(|| is_ours(name, bytes), |room| read(bytes, name, room), |refusal, held, reads| refusal.said(held, reads))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/dotfile/tests.rs"]
mod tests;
