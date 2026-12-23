//! The connectors a layout or a turn of a diagram writes. A line that is no connector follows its glued ends by its own formulas, and a
//! connector on a locked layer keeps its glue, its cells and its route. Both still join their shapes for the placing.

use std::collections::HashSet;

use diacraft_doc::{Document, SheetRef};

use super::scope::Wire;
use crate::draw::layers::Locks;
use crate::draw::read::Reader;
use crate::draw::reroute::is_wire;
use crate::draw::{Problem, scan};

/// The wires of `wires` a command writes, and how many of the others are connectors on a locked layer. One walk of the page.
pub(super) fn written(doc: &Document, page: u32, wires: &[Wire]) -> Result<(Vec<Wire>, usize), Problem> {
    let (mut open, mut locked) = (Vec::new(), 0);
    if wires.is_empty() {
        return Ok((open, locked));
    }
    let wanted: HashSet<u32> = wires.iter().map(|wire| wire.id).collect();
    let found = scan::scan(doc, page, &wanted)?.found;
    let reader = Reader::new(doc);
    let mut locks = Locks::default();
    for wire in wires {
        let Some((at, shape)) = found.get(&wire.id).and_then(|at| Some((at, doc.shape(at)?))) else { continue };
        if !is_wire(&reader, page, at) {
            continue;
        }
        if locks.of(reader.worked(), page, shape, || SheetRef::Shape(at.clone()))?.is_some() {
            locked += 1;
        } else {
            open.push(wire.clone());
        }
    }
    Ok((open, locked))
}
