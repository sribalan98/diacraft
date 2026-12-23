//! The ends of a group that is a one-dimensional shape, from its entry in DiaCraft's document file (item 5).

use diacraft_doc::{Cell, FormulaSlot, Sheet, Value};

use super::number_of;
use crate::error::OdgError;
use crate::ext::docfile::GroupEntry;
use crate::ext::payload::Glue;
use crate::read::Reader;
use crate::read::values::cells;
use crate::write::elements::groups::{KeptEnds, tolerance};
use crate::write::elements::own;

/// The names of the cells of a begin and of an end, each its `x` and then its `y`.
const ENDS: [[&str; 2]; 2] = [["BeginX", "BeginY"], ["EndX", "EndY"]];

/// The cells of the ends a group's entry holds, off the group's sheet until the group stands in the frame they are measured in: a group on the page's top level does when its entry is read, a member
/// of another once the group round it has measured it.
pub(in crate::read::elements::shapes) struct EndCells {
    /// The begin's and then the end's.
    cells: [[Option<Cell>; 2]; 2],
    /// Where the ends are in the group's own frame: `None` for an entry that does not say it, whose cells are taken as they are.
    kept: Option<KeptEnds>,
}

/// Takes the cells of the ends out of `entry`, for the group that stands on the page with the sheet `sheet`, and what they are glued to there: `None` for an entry that holds none. **An end is glued
/// only while the page has it where it was written**, as an end of a segment is: one that another program moved with its group keeps no glue, and its cells keep no formula.
#[expect(clippy::cast_precision_loss, reason = "a carried place is below 1e15 millionths of an inch, below 2^53")]
pub(super) fn take(entry: &mut GroupEntry, sheet: &Sheet) -> Option<(EndCells, Vec<Glue>)> {
    let mut cells = ENDS.map(|names| names.map(|name| entry.cells.remove(name)));
    if cells.iter().flatten().all(Option::is_none) {
        return None;
    }
    // An entry whose frame is not the one the group stands in was written beside other members: the group is read as the box of its members, and its ends keep their places beside their middle.
    let kept = entry.ends.map(|ends| match entry.frame.as_ref() {
        Some(frame) if !stands_in(sheet, frame.size, frame.pin) => ends.in_box_of_members(frame, size_of(sheet)),
        _ => ends,
    });
    let on_page = kept.zip(own::local_to_parent(sheet)).map(|(ends, map)| ends.placed(&map));
    let mut glue = std::mem::take(&mut entry.connects);
    glue.retain(|end| {
        let near = |now: f64, want: i64| (now - want as f64 / 1.0e6).abs() <= crate::ext::tier3::FRAME_TOLERANCE;
        let held = on_page.is_some_and(|[begin, last]| {
            let at = if end.begin { begin } else { last };
            near(at.0, end.at.0) && near(at.1, end.at.1)
        });
        if !held {
            for cell in cells[usize::from(!end.begin)].iter_mut().flatten() {
                cell.formula = FormulaSlot::Absent;
                cell.error = None;
            }
        }
        held
    });
    Some((EndCells { cells, kept }, glue))
}

/// The size of the group whose sheet is `sheet`.
fn size_of(sheet: &Sheet) -> (f64, f64) {
    (number_of(sheet, "Width").unwrap_or(0.0), number_of(sheet, "Height").unwrap_or(0.0))
}

/// Whether the group stands in the frame of the size `size` with its local pin at `pin`.
fn stands_in(sheet: &Sheet, size: (f64, f64), pin: (f64, f64)) -> bool {
    let near = tolerance(size.0.abs().max(size.1.abs()));
    let (w, h) = size_of(sheet);
    let (x, y) = (number_of(sheet, "LocPinX").unwrap_or(0.0), number_of(sheet, "LocPinY").unwrap_or(0.0));
    [(w, size.0), (h, size.1), (x, pin.0), (y, pin.1)].iter().all(|(now, was)| (now - was).abs() <= near)
}

/// Puts the ends of a group on its sheet, which has the group in the frame they are measured in: each cell as the entry holds it while its value is where the group's frame has the end, at the precision
/// a frame formula is held to; else the place the frame gives, with no formula, and the read says so once.
pub(super) fn put(r: &mut Reader, sheet: &mut Sheet, ends: EndCells) -> Result<(), OdgError> {
    let near = tolerance(size_of(sheet).0.abs().max(size_of(sheet).1.abs()));
    let placed = ends.kept.zip(own::local_to_parent(sheet)).map(|(kept, map)| kept.placed(&map));
    let mut stale = false;
    for (which, (names, cells)) in ENDS.into_iter().zip(ends.cells).enumerate() {
        for (axis, (name, cell)) in names.into_iter().zip(cells).enumerate() {
            let Some(mut cell) = cell else { continue };
            let now = placed.and_then(|ends| ends.get(which).map(|p| if axis == 0 { p.0 } else { p.1 })).filter(|v| v.is_finite());
            if let Some(now) = now
                && !cell.value.as_ref().and_then(Value::number).is_some_and(|was| (was - now).abs() <= near)
            {
                cell.value = Some(cells::number(now));
                cell.formula = FormulaSlot::Absent;
                cell.error = None;
                stale = true;
            }
            super::put(r, sheet, name, cell)?;
        }
    }
    if stale {
        r.report.carry.stale = r.report.carry.stale.saturating_add(1);
        r.warn_once("diacraft_group_ends_moved", || {
            "the ends of a line or a connector that is a group are where its members are now: another program moved the group, so what its ends were worked out from or joined to is left out".to_owned()
        });
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/group_ends/tests.rs"]
mod tests;
