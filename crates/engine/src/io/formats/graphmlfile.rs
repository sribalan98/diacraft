//! Opens a GraphML file as a new drawing of shapes and glued connectors.
//!
//! The reader ([`diacraft_graphml`]) says what the file holds; here each of its graphs becomes a page: each node a shape (`nodes`), a group of the file a container round its members
//! (`frames`), each edge a connector glued to its two shapes (`edges`) and the values of both Shape Data (`values`). A page stands as the file's layout says or is laid out
//! (`arrange`). What could not be kept is told on the card (`words`).
//!
//! An import is a new drawing, as a draw.io file's is: the session keeps no file and no bytes, and the drawing opens clean with nothing to undo. A file is read as GraphML when its name ends
//! in `.graphml` and no other reader has claimed its bytes.

mod arrange;
mod edges;
mod frames;
mod look;
mod nest;
mod nodes;
mod plane;
mod values;
pub(crate) mod words;

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Connects, Document};
use diacraft_graphml::notes::class;
use diacraft_graphml::{Drawing, ErrorKind, Graph, Notes};

use crate::Session;
use crate::drawiofile::Done;
use crate::error::{Result, cannot_open};
use crate::graphpage::arrange::Drawn;
use crate::graphpage::lettering::{Families, Ruler, faces};
use crate::graphpage::refusal::{Refusal, Trouble};
use crate::graphpage::{Meter, NoMemory};
use crate::import::Imported;
use crate::memory::Reservation;

/// The longest the drawing's name is, in characters.
const NAME_CHARS: usize = 128;

/// The longest a page's name is, in characters: the most a person may give one.
const PAGE_NAME_CHARS: usize = 31;

/// The class of a refusal for memory.
const OUT_OF_MEMORY: &str = "graphml_out_of_memory";

/// What every page of a drawing shares while it is made.
struct Making {
    meter: Meter,
    families: Families,
    ruler: Ruler,
    notes: Notes,
}

fn has_extension(name: &str, wanted: &str) -> bool {
    Path::new(name).extension().and_then(|end| end.to_str()).is_some_and(|end| end.eq_ignore_ascii_case(wanted))
}

/// Whether `name` is a GraphML file's.
pub(crate) fn is_named(name: &str) -> bool {
    has_extension(name, "graphml")
}

/// Whether `name` is that of a GraphML file in its compressed form, which is refused in words of its own.
pub(crate) fn is_compressed(name: &str) -> bool {
    has_extension(name, "graphmlz")
}

/// Whether `bytes`, the file called `name`, are for this reader once every reader that knows its files by their bytes has passed on them. A package is left to the VSDX reader, unless its name
/// says that it is this format compressed.
pub(crate) fn is_ours(name: &str, bytes: &[u8]) -> bool {
    is_compressed(name) || (is_named(name) && !crate::import::is_package(bytes))
}

/// The refusal of a file the reader would not read.
fn refusal(error: &diacraft_graphml::Error) -> Refusal {
    let (trouble, class) = match error.kind {
        ErrorKind::NotGraphml => (Trouble::NotOurs, "graphml_not_a_graph"),
        ErrorKind::Damaged => (Trouble::Damaged, "graphml_damaged"),
        ErrorKind::TooLarge => (Trouble::TooLarge, "graphml_too_large"),
        ErrorKind::OutOfMemory => (Trouble::Memory, OUT_OF_MEMORY),
    };
    Refusal { trouble, class, words: error.to_string() }
}

/// The refusal of a compressed file.
fn compressed() -> Refusal {
    let words = "this is compressed GraphML (.graphmlz), which DiaCraft does not read: save it as a .graphml file, and open that".to_owned();
    Refusal { trouble: Trouble::NotOurs, class: "graphml_compressed", words }
}

/// Whether `words` are those the file called `name` is refused in here. They say what a person can mend in a text, so a window shows them as they are.
pub fn is_refusal(name: &str, words: &str) -> bool {
    if !(is_named(name) || is_compressed(name)) {
        return false;
    }
    words.starts_with("this graph cannot be read (graphml_damaged): ")
        || words.starts_with("this graph is too big to open safely (graphml_too_large): ")
        || words.starts_with("this graph is too big to open safely (graphml_out_of_memory): ")
        || words.ends_with(" (graphml_not_a_graph)")
        || words.ends_with(" (graphml_compressed)")
}

/// Reads `bytes`, the file called `name`, within `reserved` bytes for the file, what is read of it and the drawing.
fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<(Document, Imported), Refusal> {
    if is_compressed(name) {
        return Err(compressed());
    }
    let allowance = usize::try_from(reserved).unwrap_or(usize::MAX);
    let source = diacraft_graphml::read(bytes, allowance).map_err(|error| refusal(&error))?;
    let file_name = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let room = reserved.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    let (mut doc, imported) = drawing(source, file_name, room).map_err(|NoMemory| Refusal::memory(OUT_OF_MEMORY))?;
    let stem = Path::new(file_name).file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, NAME_CHARS));
    }
    Ok((doc, imported))
}

/// The drawing of `source`: a page for each of its graphs.
fn drawing(source: Drawing, file_name: &str, room: u64) -> std::result::Result<(Document, Imported), NoMemory> {
    let Drawing { graphs, notes } = source;
    let mut making = Making { meter: Meter { left: room }, families: Families::new(), ruler: Ruler::new(), notes };
    let mut doc = crate::graphpage::blank(graphs.iter().all(|graph| graph.nodes.is_empty()))?;
    let mut pages = Vec::with_capacity(graphs.len());
    for (at, graph) in graphs.iter().enumerate() {
        let page = if at == 0 { doc.pages.get(0).map(|page| page.id).ok_or(NoMemory)? } else { doc.add_page(None).map_err(|_| NoMemory)? };
        if graphs.len() > 1 {
            name_page(&mut doc, page, graph);
        }
        let (layout, drawn) = fill_page(&mut doc, at, graph, &mut making)?;
        pages.push((page, layout, drawn));
    }
    drop(graphs);
    doc.fonts = faces(std::mem::take(&mut making.families), Families::new());
    let arranged = arrange::arrange(&mut doc, &pages, room)?;
    let mut imported = Imported::of_notes(file_name, &making.notes, arranged.refused.as_deref().map(|why| (class::LAYOUT_REFUSED, why)));
    imported.left_unrouted = arranged.left_unrouted;
    Ok((doc, imported))
}

/// Calls the page after its graph, when a person could give it that name.
fn name_page(doc: &mut Document, page: u32, graph: &Graph) {
    let Some(id) = graph.id.as_deref().map(str::trim).filter(|id| id.chars().count() <= PAGE_NAME_CHARS) else { return };
    if crate::shown(id, PAGE_NAME_CHARS) == id && doc.check_free_page_name(id, Some(page)).is_ok() {
        // The name was checked: a page that would not take it keeps its own.
        let _ = doc.rename_page(page, id);
    }
}

/// Puts the shapes of `graph` on page number `at` of the drawing. → how the page stands, and what of its connectors the arranging works on.
fn fill_page(doc: &mut Document, at: usize, graph: &Graph, making: &mut Making) -> std::result::Result<(arrange::Layout, Drawn), NoMemory> {
    let layout = arrange::Layout::of(graph, &mut making.notes);
    let mut nodes = nodes::make(graph, layout, making)?;
    let edges = edges::make(graph, layout, &mut nodes, making)?;
    frames::dress(graph, &mut nodes, &edges.glue, &mut making.meter)?;
    if let Some(page) = doc.pages.get_mut(at).map(Arc::make_mut) {
        nodes.shapes.into_iter().chain(edges.shapes).for_each(|shape| page.push_shape(Arc::new(shape)));
        page.connects = Connects::from_vec(edges.glue);
    }
    let bundles = edges.bundles.into_values().filter(|bundle| bundle.len() > 1).collect();
    let texts = nodes.texts.into_iter().chain(edges.texts).collect();
    Ok((layout, Drawn { unrouted: edges.unrouted, texts, bundles, names: edges.names }))
}

/// Reads `bytes`, the file at `path`, and makes its drawing the session's. Any refusal is an error in words, and the session is as it was.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Done> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    let (doc, imported) = read(&bytes, path, reservation.bytes())
        .map_err(|refusal| cannot_open(cmd, refusal.problem(&held), refusal.said(&held, reservation.beside_reads())))?;
    drop(bytes);
    let pages = doc.pages.len();
    s.replace_document(cmd, doc)?;
    Ok(Done { imported, form: "text", pages, bytes: size })
}

/// A GraphML file read with no session, for the command line's `export`: `Ok(None)` for a file with another name and for a package, which the caller gives to the next reader.
///
/// # Errors
/// The words of the refusal.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    super::read_unattended(|| is_ours(name, bytes), |room| read(bytes, name, room), |refusal, held, reads| refusal.said(held, reads))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/graphmlfile/tests.rs"]
mod tests;
