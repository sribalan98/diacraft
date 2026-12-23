//! **How large the pages and masters of a drawing are as the parts of a VSDX file**, for a caller that asks before a save whether a file takes them.

use diacraft_doc::{Connects, Document, Kept, ShapeList};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::model::written_len;

use super::trees::build::{PartRoom, connects_el_with, rest_of, shape_el, shapes_el_with, tally};
use super::{R, WriteError};

/// The items of the root of a page part, at the most: itself, its declarations and what it says of its white space.
const ROOT_ITEMS: usize = 16;

/// **The most XML items, and the most bytes, of a page or master part of `doc`** as the writer makes it from the model, neither less than the part has. `None` when the shapes of one
/// are more than the reader takes of a part. The shapes are made one after the other and let go of, so that no more than one top-level shape is held as a tree. A shape that the writer
/// refuses for another reason than a size counts nothing: the save says why.
pub fn largest_part(doc: &Document) -> Option<(u64, u64)> {
    let pages = doc.pages.iter().map(|p| (&p.shapes, &p.connects, rest_of(&p.ext, "Shapes"), rest_of(&p.ext, "Connects")));
    let masters = doc.masters.iter().map(|m| (&m.shapes, &m.connects, rest_of(&m.ext, "Shapes"), rest_of(&m.ext, "Connects")));
    let mut largest = (0, 0);
    for (shapes, connects, shapes_kept, connects_kept) in pages.chain(masters) {
        let (items, bytes) = part(shapes, connects, shapes_kept, connects_kept).ok()?;
        largest = (largest.0.max(items), largest.1.max(bytes));
    }
    Some(largest)
}

/// The items and the bytes of one part, whose elements of shapes and of connects keep `shapes_kept` and `connects_kept`. The error is that of a part with no room.
fn part(shapes: &ShapeList, connects: &Connects, shapes_kept: Option<&Kept>, connects_kept: Option<&Kept>) -> R<(u64, u64)> {
    let _room = PartRoom::enter(ROOT_ITEMS, 0);
    let (mut items, mut bytes) = (ROOT_ITEMS as u64, 0_u64);
    let mut add = |made: R<El>| match made {
        Ok(el) => {
            bytes = bytes.saturating_add(written_len(&el));
            items = items.saturating_add(tally(&[Node::El(el)]).0 as u64);
            Ok(())
        }
        Err(refused @ WriteError::Limit(_)) => Err(refused),
        Err(_) => Ok(()),
    };
    for shape in shapes.iter() {
        add(shape_el(shape, 0))?;
    }
    add(shapes_el_with(&ShapeList::default(), 0, shapes_kept))?;
    add(connects_el_with(&connects.written(), connects_kept))?;
    Ok((items, bytes))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/write/part_size/tests.rs"]
mod tests;
