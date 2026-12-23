//! What the importers of graphs draw with: a page whose shapes are the nodes of a graph and whose connectors are its edges.
//!
//! A reader says what a file holds and its importer (`dotfile`, `graphmlfile`, `bpmnfile`) what that becomes. The parts that are the same for several are here: the cells of a line and a fill
//! ([`cells`]), the text of a label and its size ([`lettering`]), a node's shape with the four connection points every node has ([`node`]) or made from a master ([`instances`]), a connector's
//! frame and path ([`path`]), the sides the two ends of a loop stand at ([`loop_sides`]), the two ends of a loop kept apart ([`parted`]), the working out, routing and laying out of the page
//! ([`arrange`]), and what a refusal says ([`refusal`]).

pub(crate) mod arrange;
pub(crate) mod cells;
pub(crate) mod instances;
pub(crate) mod lettering;
pub(crate) mod loop_sides;
pub(crate) mod node;
pub(crate) mod parted;
pub(crate) mod path;
pub(crate) mod refusal;

use diacraft_doc::Document;

/// The space a node leaves round its label, across and up and down, in inches.
pub(crate) use diacraft_dot::look::LABEL_SPACE;

/// There is not enough memory left for the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NoMemory;

/// What the drawing may still hold, in bytes: charged for each shape before it is made, so that a graph too large is refused before the memory is taken.
pub(crate) struct Meter {
    pub(crate) left: u64,
}

impl Meter {
    pub(crate) fn charge(&mut self, bytes: usize) -> Result<(), NoMemory> {
        let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
        self.left = self.left.checked_sub(bytes).ok_or(NoMemory)?;
        Ok(())
    }
}

/// The new drawing a file's shapes go into. For a file that draws nothing, which `is_empty` says, it is the one a person starts with.
pub(crate) fn blank(is_empty: bool) -> Result<Document, NoMemory> {
    if !is_empty {
        return Ok(Document::new_blank());
    }
    let start = crate::template::BLANK.start(crate::template::system_units());
    crate::template::document("file.open", &crate::template::BLANK, start).map_err(|_| NoMemory)
}
