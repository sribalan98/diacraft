//! Moving several guides of a page together.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Owner, Shape, ShapeRef, ShapeType, SheetRef};

use super::super::grid::Axis;
use super::super::page::{GuideLine, GuidePoint};
use crate::draw::{Problem, Reader, checked, settle, sheet_refs, units_per_inch, write_length};

/// How far a guide's pin may stand from the place a move would put it, in paper inches, and still have followed it.
const FOLLOWED: f64 = 1.0e-6;

struct Pin {
    id: u32,
    sheet: SheetRef,
    cell: &'static str,
    to: f64,
    follows: bool,
}

/// Moves the guides `ids` by `(dx, dy)` paper inches, writing their pins together and settling the page once, and again only a guide whose
/// pin did not follow its own formula by the whole offset.
pub(super) fn move_together(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    lines: &HashMap<u32, GuideLine>,
    points: &HashMap<u32, GuidePoint>,
    (dx, dy): (f64, f64),
) -> Result<bool, Problem> {
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let mut places: HashMap<u32, ShapeRef> = HashMap::new();
    if let Some(p) = doc.page(page) {
        for (i, shape) in p.shapes.iter().enumerate() {
            if shape.kind != ShapeType::Guide || shape.del || !wanted.contains(&shape.id) {
                continue;
            }
            if let Ok(i) = u32::try_from(i) {
                places.entry(shape.id).or_insert_with(|| ShapeRef::top(Owner::Page(page), i));
            }
        }
    }
    for id in ids {
        if !places.contains_key(id) {
            return Err(Problem::bad(format!("page {page} has no guide {id}")));
        }
    }
    let k = units_per_inch(doc, page);
    let reader = Reader::new(doc);
    let mut pins: Vec<Pin> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for id in ids {
        if !seen.insert(*id) {
            continue;
        }
        let Some(at) = places.get(id) else { continue };
        let sheet = SheetRef::Shape(at.clone());
        let shape = doc.shape(at).map(|s| s.as_ref());
        if points.contains_key(id) {
            for (cell, offset) in [("PinX", dx), ("PinY", dy)] {
                if offset == 0.0 {
                    continue;
                }
                let delta = checked(cell, offset * k)?;
                let to = checked(cell, reader.number(&sheet, cell) + delta)?;
                pins.push(Pin { id: *id, sheet: sheet.clone(), cell, to, follows: follows(shape, cell, &wanted) });
            }
        } else if let Some(line) = lines.get(id) {
            let offset = if line.axis == Axis::X { dx } else { dy };
            if offset == 0.0 {
                continue;
            }
            let cell = if line.axis == Axis::X { "PinX" } else { "PinY" };
            let delta = checked(cell, offset * k)?;
            let to = checked(cell, reader.number(&sheet, cell) + delta)?;
            pins.push(Pin { id: *id, sheet, cell, to, follows: follows(shape, cell, &wanted) });
        }
    }
    if pins.is_empty() {
        return Ok(false);
    }
    let mut moved: Vec<u32> = Vec::new();
    for pin in &pins {
        if !moved.contains(&pin.id) {
            moved.push(pin.id);
        }
    }
    let before = doc.clone();
    for pin in pins.iter().filter(|pin| !pin.follows) {
        write_length(doc, &pin.sheet, pin.cell, pin.to)?;
    }
    settle(doc, &before, page, &moved, &[])?;
    let following: Vec<&Pin> = pins.iter().filter(|pin| pin.follows).collect();
    if !following.is_empty() {
        let before = doc.clone();
        let mut wrote = false;
        for pin in following {
            if (Reader::new(doc).number(&pin.sheet, pin.cell) - pin.to).abs() > FOLLOWED * k {
                write_length(doc, &pin.sheet, pin.cell, pin.to)?;
                wrote = true;
            }
        }
        if wrote {
            settle(doc, &before, page, &moved, &[])?;
        }
    }
    Ok(true)
}

/// Whether the cell `cell` of `shape` has a formula that names a sheet and every sheet it names is one of `wanted`.
fn follows(shape: Option<&Shape>, cell: &str, wanted: &HashSet<u32>) -> bool {
    let Some(source) = shape.and_then(|s| s.sheet.cell(cell)).and_then(|c| c.formula.text()) else { return false };
    let refs = sheet_refs(source);
    !refs.is_empty() && refs.iter().all(|(_, _, id)| wanted.contains(id))
}
