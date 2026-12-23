//! The frame of a one-dimensional shape behind its ends (**MOVE-1D**): what a command that writes the end cells writes into `PinX`, `PinY`, `Width`, `Angle` and `LocPinX` where no formula does it.
//!
//! A command of DiaCraft's writes the end cells and lets the frame's formulas follow. A file of another program may hold the frame as numbers, and then the line would be drawn where it was. So
//! each of those cells that holds a value only takes the value that follows from the ends, and a formula, `GUARD` among them, stays. A `LocPinX` that is a number names a point of the line, so it
//! keeps its share of the line ([`stretched`]). [`follow_ends`] plans those values, [`write_planned`] writes planned ends with them, and [`super::write_frame`], which writes a drawn line's rows
//! afresh, asks [`holds_a_value`] for each of its cells.

use diacraft_doc::{CellAddr, Document, FormulaSlot, SheetRef};
use diacraft_formula::CellRef;

use super::NO_CHORD;
use crate::draw::arrange::{Kind, SAME_PLACE, Write, apply, same_angle, tidy_angle};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::{Problem, checked, write_length};

/// A `Width` this close to the chord's length, as a share of it, is the chord's length.
const ALONG: f64 = 1.0e-3;

/// The cells of the ends, in pairs: the begin and the end.
const ENDS: [(&str, &str); 2] = [("BeginX", "BeginY"), ("EndX", "EndY")];

/// Whether the cell `name` holds no formula of its own, on the shape or its master: a command writes only such a cell of the frame.
pub(super) fn holds_a_value(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader
        .resolver()
        .resolve(sheet, &CellAddr::direct(name))
        .and_then(|found| found.formula.cell)
        .is_none_or(|cell| !matches!(cell.formula, FormulaSlot::Local(_)))
}

/// The ends of the shape at `sheet` as `reader` has them, the begin and the end.
pub(super) fn ends_of(reader: &Reader<'_>, sheet: &SheetRef) -> [P; 2] {
    ENDS.map(|(x, y)| (reader.number(sheet, x), reader.number(sheet, y)))
}

/// Adds to `writes` the cells of the frame of the one-dimensional shape at `sheet` that follow its ends from where `reader` has them to `now` (the begin and the end, in the parent's frame).
/// Nothing is added when neither end moves. The pin keeps its place along the chord. `Width`, `LocPinX` and `Angle` follow a frame that lies along the chord ([`lies_along`]).
pub(in crate::draw) fn follow_ends(reader: &Reader<'_>, sheet: &SheetRef, now: [P; 2], writes: &mut Vec<Write>) {
    follow_from(reader, sheet, ends_of(reader, sheet), now, writes);
}

/// Writes into the frame of the one-dimensional shape `id` of page `page` what follows its ends from where `before` has them to where `doc` has them, when they were written already. The frame
/// of a route that DiaCraft wrote is left to the router, which makes it again.
pub(in crate::draw) fn follow_written_ends(doc: &mut Document, before: &Document, page: u32, id: u32) -> Result<(), Problem> {
    let mut writes = Vec::new();
    {
        let reader = Reader::new(doc);
        let Some(at) = reader.find(page, id) else { return Ok(()) };
        let sheet = SheetRef::Shape(at);
        if !reader.is_routed(&sheet) {
            follow_from(&reader, &sheet, ends_of(&Reader::new(before), &sheet), ends_of(&reader, &sheet), &mut writes);
        }
    }
    apply(doc, writes)
}

/// [`follow_ends`] for a frame whose ends went from `was` to `now`.
fn follow_from(reader: &Reader<'_>, sheet: &SheetRef, was: [P; 2], now: [P; 2], writes: &mut Vec<Write>) {
    let [(bx, by), (ex, ey)] = was;
    let [(cx, cy), (dx, dy)] = now;
    if [bx - cx, by - cy, ex - dx, ey - dy].iter().all(|d| d.abs() <= SAME_PLACE) {
        return;
    }
    let (old, new) = ((ex - bx, ey - by), (dx - cx, dy - cy));
    let (long, longer) = (old.0.hypot(old.1), new.0.hypot(new.1));
    let mut put = |name: &'static str, kind: Kind, value: f64| {
        if holds_a_value(reader, sheet, name) {
            writes.push(Write { sheet: sheet.clone(), name, kind, value });
        }
    };
    let pin = (reader.number(sheet, "PinX"), reader.number(sheet, "PinY"));
    let moved = carried(pin, was, now);
    for (name, from, to) in [("PinX", pin.0, moved.0), ("PinY", pin.1, moved.1)] {
        if (to - from).abs() > SAME_PLACE {
            put(name, Kind::Length, to);
        }
    }
    if !lies_along(reader, sheet, long) {
        return;
    }
    if (longer - long).abs() > SAME_PLACE {
        put("Width", Kind::Length, longer);
        let local = reader.number(sheet, "LocPinX");
        if let Some(kept) = stretched(local, long, longer) {
            put("LocPinX", Kind::Length, kept);
        }
    }
    if longer > NO_CHORD {
        let angle = reader.number(sheet, "Angle");
        let heading = new.1.atan2(new.0);
        let turned = if long > NO_CHORD { angle + heading - old.1.atan2(old.0) } else { heading };
        if !same_angle(angle, turned) {
            put("Angle", Kind::Angle, tidy_angle(turned));
        }
    }
}

/// Where a `LocPinX` of `local` is once the chord it lies on is `now` long and no longer `was`: at the same share of it. `None` when it stays, and for a chord that had no length.
pub(super) fn stretched(local: f64, was: f64, now: f64) -> Option<f64> {
    if was <= NO_CHORD {
        return None;
    }
    let kept = local * now / was;
    ((kept - local).abs() > SAME_PLACE).then_some(kept)
}

/// `p` at the same share of the way along the chord and the same distance beside it, once the ends go from `was` to `now`. A chord that had no length has no way along it: `p` goes with the begin.
fn carried(p: P, was: [P; 2], now: [P; 2]) -> P {
    let [b, e] = was;
    let [c, d] = now;
    let (old, new) = ((e.0 - b.0, e.1 - b.1), (d.0 - c.0, d.1 - c.1));
    let long = old.0.hypot(old.1);
    if long <= NO_CHORD {
        return (p.0 + c.0 - b.0, p.1 + c.1 - b.1);
    }
    let longer = new.0.hypot(new.1);
    let heading = if longer > NO_CHORD { (new.0 / longer, new.1 / longer) } else { (0.0, 0.0) };
    let (rx, ry) = (p.0 - b.0, p.1 - b.1);
    let share = (rx * old.0 + ry * old.1) / (long * long);
    let beside = (old.0 * ry - old.1 * rx) / long;
    (c.0 + share * new.0 - beside * heading.1, c.1 + share * new.1 + beside * heading.0)
}

/// Whether the x axis of the frame runs along the chord, which is `long` now: `Width` is that length, and no formula of the size reads the ends along one axis only. A level or a flipped frame of a
/// stencil does that: its `Angle` stays 0 beside a `Width` of `EndX-BeginX`.
fn lies_along(reader: &Reader<'_>, sheet: &SheetRef, long: f64) -> bool {
    (reader.number(sheet, "Width") - long).abs() <= ALONG * long.max(1.0)
        && !["Width", "Height"].iter().any(|name| reads_one_axis(reader, sheet, name))
}

/// Whether the formula of the cell `name` reads the ends along one axis only, as `EndX-BeginX` and `ABS(EndY-BeginY)` do.
fn reads_one_axis(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    let Some(cell) = reader.resolver().resolve(sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell) else { return false };
    let FormulaSlot::Local(formula) = &cell.formula else { return false };
    let Ok(spans) = diacraft_formula::reference_spans(&formula.source) else { return false };
    let reads = |cells: [&str; 2]| spans.iter().any(|span| cells.iter().any(|cell| is_own(&span.reference, cell)));
    reads(["BeginX", "EndX"]) != reads(["BeginY", "EndY"])
}

/// Whether the reference names the cell `name` of the sheet that holds it.
fn is_own(reference: &CellRef, name: &str) -> bool {
    reference.qualifiers.is_empty() && matches!(reference.path.as_slice(), [only] if only.index.is_none() && only.name.eq_ignore_ascii_case(name))
}

/// Writes the planned lengths (`sheet`, cell, value) and, for each shape whose ends are among them, the cells of its frame that follow the ends ([`follow_ends`]). The cells of one shape are
/// planned next to each other. The frames are written first, so a planned value for a cell of a frame stands.
pub(in crate::draw) fn write_planned(doc: &mut Document, planned: Vec<(SheetRef, &'static str, f64)>) -> Result<(), Problem> {
    let mut frames = Vec::new();
    {
        let reader = Reader::new(doc);
        for shape in planned.chunk_by(|a, b| a.0 == b.0) {
            let Some((sheet, ..)) = shape.first() else { continue };
            if !shape.iter().any(|(_, name, _)| ENDS.iter().any(|(x, y)| name == x || name == y)) {
                continue;
            }
            let mut now = ends_of(&reader, sheet);
            for ((x, y), end) in ENDS.iter().zip(&mut now) {
                for (_, name, value) in shape {
                    if name == x {
                        end.0 = *value;
                    }
                    if name == y {
                        end.1 = *value;
                    }
                }
            }
            follow_ends(&reader, sheet, now, &mut frames);
        }
    }
    apply(doc, frames)?;
    for (sheet, name, value) in planned {
        write_length(doc, &sheet, name, checked(name, value)?)?;
    }
    Ok(())
}
