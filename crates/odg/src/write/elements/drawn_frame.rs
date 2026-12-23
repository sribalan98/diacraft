//! **The frame a shape of a negative or a zero side is drawn on**: `svg:width` and `svg:height` are lengths above 0, and the `Width` and
//! `Height` of a drawing need not be (a line drawn to the left, a flat arrow).
//!
//! [`drawn_sheet`] gives the sheet of such a shape on a frame of the same middle and the same axes whose sides are above 0: nothing is mirrored, so every point of the outline and of the text block
//! stays where it is on the page, and an arc keeps its way round. What the shape itself holds rides in DiaCraft's data as ever; this sheet is only what the element is written from.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Cells, Row, Section, Sheet, Value};

use super::own::{cell_number, frame_number};

/// The height a group of no height (and the width one of no width) is drawn with: room for its words, and a view box for its outline.
pub(crate) const LEAST_SIDE: f64 = 0.25;

/// How a frame's side is drawn: its length, and how far a coordinate along it is moved so that the middle stays.
#[derive(Clone, Copy, Debug)]
struct Side {
    /// The side as the sheet has it, which may be negative or 0.
    was: f64,
    /// The side it is drawn with.
    now: f64,
}

/// The names of the cells that hold a coordinate along the width, those along the height, and whether they are shares of the frame.
type Coordinates = (&'static [&'static str], &'static [&'static str], bool);

impl Side {
    /// The side `was` drawn at its length, or at `least` when it has none.
    fn of(was: f64, least: f64) -> Side {
        Side { was, now: if was == 0.0 { least } else { was.abs() } }
    }

    /// How far a coordinate along the side is moved.
    fn shift(self) -> f64 {
        (self.now - self.was) / 2.0
    }

    /// The share `k` of the side as it was, as a share of the side as it is drawn.
    fn share(self, k: f64) -> f64 {
        if self.now == 0.0 { k } else { (k * self.was + self.shift()) / self.now }
    }
}

/// Whether a side of the frame of `sheet` is below 0.
pub(crate) fn is_backward(sheet: &Sheet) -> bool {
    ["Width", "Height"].iter().any(|side| cell_number(sheet, side).is_some_and(|v| v < 0.0))
}

/// The sheet a shape with a side below 0 is written from ([`drawn_sheet`]; a side of 0 stays): `None` for any other shape, which is written from its own.
pub(crate) fn backward(sheet: &Sheet) -> Option<Sheet> {
    is_backward(sheet).then(|| drawn_sheet(sheet, 0.0).map(Cow::into_owned)).flatten()
}

/// `sheet` on a frame whose sides are above 0, and `sheet` itself when they are already. A side of 0 is drawn `least` long (0 keeps it). `None` for a frame that is not finite numbers.
///
/// The outline is given as the values its cells hold. One whose rows hold points in a text (a polyline, a spline of the `NURBSTo` form) or a coordinate that is no number is left out whole, as an
/// outline no path can draw is.
pub(crate) fn drawn_sheet(sheet: &Sheet, least: f64) -> Option<Cow<'_, Sheet>> {
    let side = |name: &str| frame_number(sheet, name).filter(|v| v.is_finite());
    let (w, h) = (side("Width")?, side("Height")?);
    if w > 0.0 && h > 0.0 {
        return Some(Cow::Borrowed(sheet));
    }
    let (x, y) = (Side::of(w, least), Side::of(h, least));
    let mut out = sheet.clone();
    for (side, size, pin) in [(x, "Width", "LocPinX"), (y, "Height", "LocPinY")] {
        put(&mut out.cells, size, side.now);
        put(&mut out.cells, pin, frame_number(sheet, pin)? + side.shift());
    }
    text_block(sheet, &mut out.cells, (x, y));
    let moved: Option<Vec<Arc<Section>>> = sheet.sections.iter().map(|section| moved_section(section, (x, y))).collect();
    match moved {
        Some(sections) => out.sections = sections,
        None => out.sections.retain(|section| section.name.as_str() != "Geometry"),
    }
    Some(Cow::Owned(out))
}

/// The cells of the text block of `sheet` in the frame whose sides are drawn as `sides` say, put in `cells`: its middle where it is, and its sides above 0.
fn text_block(sheet: &Sheet, cells: &mut Cells, (x, y): (Side, Side)) {
    for (side, size, pin, local) in [(x, "TxtWidth", "TxtPinX", "TxtLocPinX"), (y, "TxtHeight", "TxtPinY", "TxtLocPinY")] {
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite());
        if let Some(at) = number(pin) {
            put(cells, pin, at + side.shift());
        }
        let Some(was) = number(size) else { continue };
        let block = Side::of(was, side.now);
        put(cells, size, block.now);
        if let Some(at) = number(local) {
            put(cells, local, at + block.shift());
        }
    }
}

/// `section` with its points in the frame whose sides are drawn as `sides` say: an outline or the connection points, and itself for any other section. `None` for an outline with a row whose points
/// cannot be moved; connection points with such a row stay as they are, and no glue point is made of them.
fn moved_section(section: &Arc<Section>, sides: (Side, Side)) -> Option<Arc<Section>> {
    let moved = |of: &dyn Fn(&Arc<Row>) -> Option<Arc<Row>>| {
        let rows = section.rows.iter().map(of).collect::<Option<Vec<_>>>()?;
        Some(Arc::new(Section { rows: rows.into(), ..Section::clone(section) }))
    };
    match section.name.as_str() {
        "Geometry" => moved(&|row| moved_row(row, coordinates(row.row_type.as_deref()?)?, sides)),
        "Connection" => Some(moved(&|row| moved_row(row, (&["X"], &["Y"], false), sides)).unwrap_or_else(|| Arc::clone(section))),
        _ => Some(Arc::clone(section)),
    }
}

/// The cells of a row of the type `kind` that hold a coordinate along the width and those along the height, and whether they are shares of the frame; `None` for a type whose points are in a text or
/// that is no row of an outline.
fn coordinates(kind: &str) -> Option<Coordinates> {
    Some(match kind {
        "MoveTo" | "LineTo" | "ArcTo" | "SplineStart" | "SplineKnot" => (&["X"], &["Y"], false),
        "EllipticalArcTo" | "InfiniteLine" => (&["X", "A"], &["Y", "B"], false),
        "Ellipse" => (&["X", "A", "C"], &["Y", "B", "D"], false),
        "RelMoveTo" | "RelLineTo" => (&["X"], &["Y"], true),
        "RelEllipticalArcTo" | "RelQuadBezTo" => (&["X", "A"], &["Y", "B"], true),
        "RelCubBezTo" => (&["X", "A", "C"], &["Y", "B", "D"], true),
        _ => return None,
    })
}

/// `row` with its points, in the cells the names say, in the frame whose sides are drawn as `sides` say.
fn moved_row(row: &Arc<Row>, (along, up, shares): Coordinates, (x, y): (Side, Side)) -> Option<Arc<Row>> {
    let mut out = Row::clone(row);
    for (names, side) in [(along, x), (up, y)] {
        for name in names {
            let at = row.cells.get(*name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite())?;
            put(&mut out.cells, name, if shares { side.share(at) } else { at + side.shift() });
        }
    }
    Some(Arc::new(out))
}

/// Puts the number `v` in the cell `name`, with no formula.
fn put(cells: &mut Cells, name: &str, v: f64) {
    if let Some(value) = Value::from_number(v) {
        cells.insert(CellName::new(name), Cell::constant(value));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/drawn_frame/tests.rs"]
mod tests;
