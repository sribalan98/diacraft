//! DiaCraft's reader of GraphML, with the extension that holds how a graph is drawn.
//!
//! [`read`] reads every graph of a file into plain values: its nodes and edges in the order of the file, the values they hold, and where the file gives them a look, their boxes, outlines,
//! colours, labels and paths, in the file's own units. The crate knows nothing of DiaCraft's document, which the engine makes from them, and opens, fetches and runs nothing a file names.
//!
//! **Files are hostile.** Every limit is a number in [`limits`], a file past one is refused in words that name it, and what cannot be kept is counted in [`Notes`]. The file is read as a tree
//! of bounded size whose memory is asked for first; only the nesting of graphs and ports recurses, and both are inside the tree's most depth.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod notes;

mod arrow;
mod budget;
mod error;
mod graph;
mod keys;
mod label;
mod limits;
mod look;
mod ns;
mod outline;
mod text;
mod value;

pub use error::{Error, ErrorKind};
pub use graph::{Edge, End, Graph, Named, Node};
pub use label::{Align, Label, Letters, Level};
pub use limits::{MAX_EDGES, MAX_FILE_BYTES, MAX_GRAPHS, MAX_LABEL_CHARS, MAX_NODES, MAX_POINTS, MAX_POINTS_EACH, MAX_ROWS, MAX_VALUE_BYTES};
pub use look::{Dash, EdgeLook, Geometry, Line, NodeLook, Path, Point};
pub use notes::{CASES_KEPT, Noted, Notes};
pub use outline::{CORNER_RADIUS, Outline, Share};
pub use value::Value;

use diacraft_container::xml::{XmlError, parse_measured, parse_size};
use diacraft_container::{Work, XmlLimits};

use budget::Budget;
use limits::{MAX_ATTRIBUTE_BYTES, MAX_XML_DEPTH, MAX_XML_ITEMS, TREE_ITEM_BYTES};
use ns::{At, Space};

/// What a file holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// The graphs at the top, in order. There is at least one.
    pub graphs: Vec<Graph>,
    /// What was not kept as the file has it.
    pub notes: Notes,
}

/// Reads `bytes`, with at most `allowance` bytes of memory for the file, the tree made of it and what is read from that.
///
/// # Errors
/// The file is no GraphML, its XML is damaged or holds what is refused, or a limit or the memory is passed.
pub fn read(bytes: &[u8], allowance: usize) -> Result<Drawing, Error> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(Error::too_many(MAX_FILE_BYTES, "bytes"));
    }
    // Beside the tree's items, the read holds the file, the text of a file in UTF-16, and the strings of the tree, which hold up to twice their text while they grow.
    let size = parse_size(bytes);
    let beside = (bytes.len() as u64).saturating_add(size.copy_bytes).saturating_add(size.text_bytes.saturating_mul(3));
    let room = u64::try_from(allowance).unwrap_or(u64::MAX).checked_sub(beside).ok_or_else(Error::memory)?;
    let affordable = usize::try_from(room / TREE_ITEM_BYTES).unwrap_or(usize::MAX);
    let limits = XmlLimits { max_depth: MAX_XML_DEPTH, max_nodes: MAX_XML_ITEMS.min(affordable), max_attr_bytes: MAX_ATTRIBUTE_BYTES };
    let (root, items) = parse_measured(bytes, &limits, &mut Work::default()).map_err(|error| match error {
        XmlError::TooManyNodes { .. } if affordable < MAX_XML_ITEMS => Error::memory(),
        error => Error::of_xml(&error, bytes),
    })?;
    let left = room.saturating_sub((items as u64).saturating_mul(TREE_ITEM_BYTES));
    let root = At::root(&root)?;
    if root.space != Space::Graphml || root.name() != "graphml" {
        return Err(Error::not_graphml("this is not a GraphML file: its root is not a graphml element"));
    }
    let mut notes = Notes::default();
    let mut budget = Budget::new(usize::try_from(left).unwrap_or(usize::MAX));
    let graphs = graph::read(&root, &mut budget, &mut notes)?;
    Ok(Drawing { graphs, notes })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/graphml/src/lib/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/graphml/src/lib/kani_proofs.rs"]
mod kani_proofs;
