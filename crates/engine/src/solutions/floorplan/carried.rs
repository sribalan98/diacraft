//! What a wall carries (the shape follows the wall): an edit that takes a wall and what is tied to it, a door, a window, an
//! opening, a wall fixture or a dimension, leaves the cells that name the wall as they are. A move asks before it plans its writes
//! ([`carried_moves`]); a turn, a flip, a resize and a copy, a group or an ungroup pass what they planned through [`carried_writes`].

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Shape, ShapeRef, SheetRef};

use super::Kind;
use super::hosted::{PIN, held_in, left_of, names};
use super::kinds::{kind_of, masters_of};
use super::walls::band_of;
use crate::draw::{Problem, Reader, Write, WriteKind, write_cells};

/// The cells that say where a dimension is: its ends.
const ENDS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// The places in `paths`, the shapes of a move with how far each goes, of the ones a wall carries, added to `carried`: held by a wall that the same
/// move takes just as far.
pub(crate) fn carried_moves(doc: &Document, paths: &[(u32, ShapeRef, (f64, f64))], mut carried: HashSet<usize>) -> HashSet<usize> {
    let masters = masters_of(doc);
    if masters.is_empty() {
        return carried;
    }
    let walls: HashMap<u32, (f64, f64)> = paths
        .iter()
        .filter(|(_, at, _)| doc.shape(at).is_some_and(|shape| kind_of(shape, &masters) == Some(Kind::Wall)))
        .map(|(id, _, by)| (*id, *by))
        .collect();
    if walls.is_empty() {
        return carried;
    }
    for (place, (_, at, by)) in paths.iter().enumerate() {
        let Some(shape) = doc.shape(at) else { continue };
        let Some(kind) = kind_of(shape, &masters).filter(|kind| kind.is_hosted()) else { continue };
        let cells: &[&str] = if kind == Kind::Dimension { &ENDS } else { &PIN };
        let as_far = |id: u32| walls.get(&id).is_some_and(|wall| (wall.0 - by.0).abs() < 1.0e-9 && (wall.1 - by.1).abs() < 1.0e-9);
        if cells.iter().all(|cell| names(&shape.sheet, cell).any(as_far)) {
            carried.insert(place);
        }
    }
    carried
}

/// `writes` less what the writes of a wall make for the shapes it holds. A flip of a wall with a shape it holds mirrors the shape by its own flip,
/// since its angle follows the wall: a door's across the wall, a fixture's along it, and a fixture goes to the wall's other side.
pub(crate) fn carried_writes(doc: &mut Document, writes: Vec<Write>) -> Result<Vec<Write>, Problem> {
    let masters = masters_of(doc);
    if masters.is_empty() {
        return Ok(writes);
    }
    let walls: HashSet<u32> = writes
        .iter()
        .filter_map(|write| shape_of(doc, &write.sheet))
        .filter(|shape| kind_of(shape, &masters) == Some(Kind::Wall))
        .map(|shape| shape.id)
        .collect();
    if walls.is_empty() {
        return Ok(writes);
    }
    let tied = |shape: &Shape, cell: &str| names(&shape.sheet, cell).any(|id| walls.contains(&id));
    let mut kept = Vec::with_capacity(writes.len());
    let mut other_side: Vec<ShapeRef> = Vec::new();
    for mut write in writes {
        let held = match &write.sheet {
            SheetRef::Shape(at) => doc.shape(at).and_then(|shape| Some((at, shape, kind_of(shape, &masters).filter(|kind| kind.is_hosted())?))),
            _ => None,
        };
        let Some((at, shape, kind)) = held.filter(|(_, shape, _)| tied(shape, "PinX") || tied(shape, "BeginX")) else {
            kept.push(write);
            continue;
        };
        if write.kind != WriteKind::Flag {
            if !tied(shape, write.name) {
                kept.push(write);
            }
            continue;
        }
        if kind == Kind::Dimension {
            continue;
        }
        if tied(shape, "Angle") {
            let pose = Reader::new(doc).pose(&write.sheet);
            let (name, on) = if kind == Kind::Opening { ("FlipY", pose.flip_y) } else { ("FlipX", pose.flip_x) };
            (write.name, write.value) = (name, if on { 0.0 } else { 1.0 });
            if kind == Kind::Fixture {
                other_side.push(at.clone());
            }
        }
        kept.push(write);
    }
    for at in other_side {
        cross(doc, &at, &walls)?;
    }
    Ok(kept)
}

/// The shape a sheet is, if it is one's.
fn shape_of<'a>(doc: &'a Document, sheet: &SheetRef) -> Option<&'a Shape> {
    let SheetRef::Shape(at) = sheet else { return None };
    doc.shape(at).map(|shape| &**shape)
}

/// Writes the fixture at `at`, held by one of `walls`, on the other side of that wall, as far along it as it is: before the wall's own cells are
/// written, so that the wall's mirror then takes it to the mirrored place.
fn cross(doc: &mut Document, at: &ShapeRef, walls: &HashSet<u32>) -> Result<(), Problem> {
    let writes = {
        let reader = Reader::new(doc);
        let Some(shape) = doc.shape(at) else { return Ok(()) };
        let Some(id) = names(&shape.sheet, "PinX").find(|id| walls.contains(id)) else { return Ok(()) };
        let Some(wall) = doc.find_shape(at.owner, id).and_then(|wall| band_of(&reader, id, wall)) else { return Ok(()) };
        let (along, across) = wall.pose.down(reader.pose(&SheetRef::Shape(at.clone())).pin);
        held_in(doc, &reader, at, Kind::Fixture, &wall, along, !left_of(&wall, across))
    };
    write_cells(doc, writes)
}
