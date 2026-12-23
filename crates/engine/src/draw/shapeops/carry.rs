//! Combine's sections: the rows of each original carried exactly, each keeping its kind (SHAPEOPS-COMBINE; `docs/commands/draw.md` "What is
//! written").
//!
//! A pose is a move, a turn and flips, never a scale, so each row's points are moved through it into the made shape's frame: an `ArcTo`'s bow
//! changes sign under a flip, an elliptical arc's `C` turns with the points and its `D` stays, and knots, weights and a degree stay. The
//! relative rows become absolute ones as formulas, but `RelCubBezTo` and `RelQuadBezTo` keep their kind with their shares worked out again.
//! An `InfiniteLine` is left out, and a constructor that cannot be read is carried as what it draws.

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Value};
use diacraft_geom::{GeomRow, Nurbs, Polyline};
use kurbo::{Affine, Point};

use super::operand::Sect;
use super::rows::{Frame, length, plain, share_text};
use crate::stencil::flagged_section;

/// A row in absolute coordinates, in whichever frame the points are in.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CRow {
    Move(Point),
    Line(Point),
    Arc { to: Point, bow: f64 },
    EllipticalArc { to: Point, mid: Point, angle: f64, ratio: f64 },
    Ellipse { centre: Point, first: Point, second: Point },
    Cubic { c1: Point, c2: Point, to: Point },
    Quad { c: Point, to: Point },
    Polyline { to: Point, points: Vec<Point> },
    Nurbs { to: Point, knots: NurbsKnots, last_knot: f64, degree: f64, points: Vec<(Point, f64, f64)> },
    SplineStart { to: Point, second_knot: f64, first_knot: f64, last_knot: f64, degree: f64 },
    SplineKnot { to: Point, knot: f64 },
}

/// The four cells of a `NURBSTo` row that are not a point: `A`, `B`, `C` and `D`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NurbsKnots {
    pub second_last_knot: f64,
    pub last_weight: f64,
    pub first_knot: f64,
    pub first_weight: f64,
}

/// The rows of a section, moved by `map` (the shape's own frame to the container's) from a shape of `size`, which the relative rows are shares of.
pub(crate) fn carry(rows: &[GeomRow], size: (f64, f64), map: Affine) -> Vec<CRow> {
    let [a, b, c, d, _, _] = map.as_coeffs();
    // The determinant of the linear part is -1 for a flip of one axis (and 1 for a turn, or a flip of both).
    let flipped = a * d - b * c < 0.0;
    let at = |x: f64, y: f64| map * Point::new(x, y);
    let rel = |x: f64, y: f64| map * Point::new(x * size.0, y * size.1);
    // A direction (a vector) goes through the linear part only.
    let direction = |angle: f64| {
        let v = map.as_coeffs();
        let (dx, dy) = (angle.cos(), angle.sin());
        let (x, y) = (v[0] * dx + v[2] * dy, v[1] * dx + v[3] * dy);
        y.atan2(x)
    };
    let constructor_point =
        |x: f64, y: f64, x_share: bool, y_share: bool| at(if x_share { x * size.0 } else { x }, if y_share { y * size.1 } else { y });
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let carried = match row {
            GeomRow::MoveTo { x, y } => CRow::Move(at(*x, *y)),
            GeomRow::RelMoveTo { x, y } => CRow::Move(rel(*x, *y)),
            GeomRow::LineTo { x, y } => CRow::Line(at(*x, *y)),
            GeomRow::RelLineTo { x, y } => CRow::Line(rel(*x, *y)),
            GeomRow::ArcTo { x, y, bow } => CRow::Arc { to: at(*x, *y), bow: if flipped { -*bow } else { *bow } },
            GeomRow::EllipticalArcTo { x, y, mid_x, mid_y, angle, ratio } => {
                CRow::EllipticalArc { to: at(*x, *y), mid: at(*mid_x, *mid_y), angle: direction(*angle), ratio: *ratio }
            }
            GeomRow::RelEllipticalArcTo { x, y, mid_x, mid_y, angle, ratio } => {
                CRow::EllipticalArc { to: rel(*x, *y), mid: rel(*mid_x, *mid_y), angle: direction(*angle), ratio: *ratio }
            }
            GeomRow::PolylineTo { x, y, polyline } => match polyline {
                Some(Polyline { x_is_share, y_is_share, points }) => CRow::Polyline {
                    to: at(*x, *y),
                    points: points.iter().map(|(px, py)| constructor_point(*px, *py, *x_is_share, *y_is_share)).collect(),
                },
                None => CRow::Line(at(*x, *y)),
            },
            GeomRow::NurbsTo { x, y, second_last_knot, last_weight, first_knot, first_weight, nurbs } => match nurbs {
                Some(Nurbs { last_knot, degree, x_is_share, y_is_share, points }) => CRow::Nurbs {
                    to: at(*x, *y),
                    knots: NurbsKnots {
                        second_last_knot: *second_last_knot,
                        last_weight: *last_weight,
                        first_knot: *first_knot,
                        first_weight: *first_weight,
                    },
                    last_knot: *last_knot,
                    degree: *degree,
                    points: points.iter().map(|p| (constructor_point(p.x, p.y, *x_is_share, *y_is_share), p.knot, p.weight)).collect(),
                },
                None => CRow::Move(at(*x, *y)),
            },
            GeomRow::SplineStart { x, y, second_knot, first_knot, last_knot, degree } => {
                CRow::SplineStart { to: at(*x, *y), second_knot: *second_knot, first_knot: *first_knot, last_knot: *last_knot, degree: *degree }
            }
            GeomRow::SplineKnot { x, y, knot } => CRow::SplineKnot { to: at(*x, *y), knot: *knot },
            GeomRow::RelCubBezTo { x, y, c1_x, c1_y, c2_x, c2_y } => CRow::Cubic { c1: rel(*c1_x, *c1_y), c2: rel(*c2_x, *c2_y), to: rel(*x, *y) },
            GeomRow::RelQuadBezTo { x, y, c_x, c_y } => CRow::Quad { c: rel(*c_x, *c_y), to: rel(*x, *y) },
            GeomRow::Ellipse { x, y, first_x, first_y, second_x, second_y } => {
                CRow::Ellipse { centre: at(*x, *y), first: at(*first_x, *first_y), second: at(*second_x, *second_y) }
            }
            GeomRow::InfiniteLine { .. } => continue,
        };
        out.push(carried);
    }
    out
}

// ---- writing --------------------------------------------------------------------------------------------------------------------

fn row(ix: u32, row_type: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(row_type)), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(diacraft_doc::CellName::new(name), cell);
    }
    Arc::new(row)
}

/// A number held to twelve places, as a cell: no unit.
fn number(n: f64) -> Cell {
    let n = if n.is_finite() { n } else { 0.0 };
    Cell::constant(Value::from_text(&share_text(n)))
}

/// A share of the box as a value of a cell of a relative row (`RelCubBezTo`, `RelQuadBezTo`).
fn share_value(offset: f64, size: f64) -> Cell {
    number(super::rows::share_of(offset, size))
}

fn pair(frame: &Frame, p: Point) -> String {
    format!(
        "{},{}",
        share_text(super::rows::share_of(p.x - frame.min.x, frame.width)),
        share_text(super::rows::share_of(p.y - frame.min.y, frame.height))
    )
}

/// The row `ix` for a carried row, its coordinates shares of `frame`: the constant 0 for a share of 0 and the bare `Width` or `Height` for a share of 1 (the form of a master's rows and
/// of Combine's).
fn row_of(carried: &CRow, ix: u32, frame: &Frame) -> Arc<Row> {
    row_in(carried, ix, frame, super::rows::share_cell)
}

/// The row `ix` for a carried row as the drawing tools and the edits of points write it: every coordinate a formula `Width*k` or `Height*k`, `Width*0` and `Width*1` included.
pub(crate) fn drawn_row_of(carried: &CRow, ix: u32, frame: &Frame) -> Arc<Row> {
    row_in(carried, ix, frame, super::rows::written_share_cell)
}

/// The row of a path that comes back to its first vertex, as [`drawn_row_of`] writes it, with `X` and `Y` the references to the first row of the section (`Geometry1.X1`): the path
/// stays closed when the first row changes, whatever its cells hold. `section` is the `IX` of the section and `first` that of its first row.
pub(crate) fn closing_row_of(carried: &CRow, ix: u32, frame: &Frame, section: u32, first: u32) -> Arc<Row> {
    let mut row = (*drawn_row_of(carried, ix, frame)).clone();
    tie_to_first(&mut row, &["X", "Y"], section, first);
    Arc::new(row)
}

/// Gives each of the cells `names` of `row` that it holds the reference to the cell of the same name in row `first` of section `section`, the value it had kept.
pub(crate) fn tie_to_first(row: &mut Row, names: &[&str], section: u32, first: u32) {
    for name in names.iter().copied() {
        let Some(held) = row.cells.get(name) else { continue };
        let formula = format!("Geometry{}.{name}{first}", section.saturating_add(1));
        let tied = Cell::with_formula(&formula, held.value.clone()).with_unit("IN");
        // A row that cannot take another cell keeps the numbers it has.
        row.put_cell(&diacraft_doc::CellName::new(name), tied).ok();
    }
}

fn row_in(carried: &CRow, ix: u32, frame: &Frame, share: fn(&str, f64, f64) -> Cell) -> Arc<Row> {
    let x = |p: Point| share("Width", super::rows::share_of(p.x - frame.min.x, frame.width), frame.width);
    let y = |p: Point| share("Height", super::rows::share_of(p.y - frame.min.y, frame.height), frame.height);
    let xy = |p: Point| [("X", x(p)), ("Y", y(p))];
    match carried {
        CRow::Move(p) => row(ix, "MoveTo", xy(*p).into()),
        CRow::Line(p) => row(ix, "LineTo", xy(*p).into()),
        CRow::Arc { to, bow } => {
            let [px, py] = xy(*to);
            row(ix, "ArcTo", vec![px, py, ("A", length(*bow))])
        }
        CRow::EllipticalArc { to, mid, angle, ratio } => {
            let [px, py] = xy(*to);
            row(ix, "EllipticalArcTo", vec![px, py, ("A", x(*mid)), ("B", y(*mid)), ("C", number(*angle)), ("D", number(*ratio))])
        }
        CRow::Ellipse { centre, first, second } => {
            let [px, py] = xy(*centre);
            row(ix, "Ellipse", vec![px, py, ("A", x(*first)), ("B", y(*first)), ("C", x(*second)), ("D", y(*second))])
        }
        CRow::Cubic { c1, c2, to } => {
            let (sx, sy) = (|p: Point| share_value(p.x - frame.min.x, frame.width), |p: Point| share_value(p.y - frame.min.y, frame.height));
            row(ix, "RelCubBezTo", vec![("X", sx(*to)), ("Y", sy(*to)), ("A", sx(*c1)), ("B", sy(*c1)), ("C", sx(*c2)), ("D", sy(*c2))])
        }
        CRow::Quad { c, to } => {
            let (sx, sy) = (|p: Point| share_value(p.x - frame.min.x, frame.width), |p: Point| share_value(p.y - frame.min.y, frame.height));
            row(ix, "RelQuadBezTo", vec![("X", sx(*to)), ("Y", sy(*to)), ("A", sx(*c)), ("B", sy(*c))])
        }
        CRow::Polyline { to, points } => {
            let [px, py] = xy(*to);
            let mut text = String::from("POLYLINE(0,0");
            for p in points {
                text.push(',');
                text.push_str(&pair(frame, *p));
            }
            text.push(')');
            row(ix, "PolylineTo", vec![px, py, ("A", Cell::constant(Value::from_text(&text)).with_unit("POLYLINE"))])
        }
        CRow::Nurbs { to, knots, last_knot, degree, points } => {
            let [px, py] = xy(*to);
            let mut text = format!("NURBS({},{},0,0", share_text(*last_knot), share_text(*degree));
            for (p, knot, weight) in points {
                text.push_str(&format!(",{},{},{}", pair(frame, *p), share_text(*knot), share_text(*weight)));
            }
            text.push(')');
            row(
                ix,
                "NURBSTo",
                vec![
                    px,
                    py,
                    ("A", number(knots.second_last_knot)),
                    ("B", number(knots.last_weight)),
                    ("C", number(knots.first_knot)),
                    ("D", number(knots.first_weight)),
                    ("E", Cell::constant(Value::from_text(&text)).with_unit("NURBS")),
                ],
            )
        }
        CRow::SplineStart { to, second_knot, first_knot, last_knot, degree } => {
            let [px, py] = xy(*to);
            row(
                ix,
                "SplineStart",
                vec![px, py, ("A", number(*second_knot)), ("B", number(*first_knot)), ("C", number(*last_knot)), ("D", number(*degree))],
            )
        }
        CRow::SplineKnot { to, knot } => {
            let [px, py] = xy(*to);
            row(ix, "SplineKnot", vec![px, py, ("A", number(*knot))])
        }
    }
}

/// The row `ix` for a carried row that was a **relative row** in the shape (`RelMoveTo`, `RelLineTo`, `RelEllipticalArcTo`): the same kind again, its coordinates the plain shares of
/// `frame` and not formulas of it ("a `Rel` row stays a `Rel` row with its new shares"). `None` for a row that has no relative form.
pub(crate) fn rel_row_of(carried: &CRow, ix: u32, frame: &Frame) -> Option<Arc<Row>> {
    let sx = |p: Point| share_value(p.x - frame.min.x, frame.width);
    let sy = |p: Point| share_value(p.y - frame.min.y, frame.height);
    Some(match carried {
        CRow::Move(p) => row(ix, "RelMoveTo", vec![("X", sx(*p)), ("Y", sy(*p))]),
        CRow::Line(p) => row(ix, "RelLineTo", vec![("X", sx(*p)), ("Y", sy(*p))]),
        CRow::EllipticalArc { to, mid, angle, ratio } => row(
            ix,
            "RelEllipticalArcTo",
            vec![("X", sx(*to)), ("Y", sy(*to)), ("A", sx(*mid)), ("B", sy(*mid)), ("C", number(*angle)), ("D", number(*ratio))],
        ),
        _ => return None,
    })
}

/// The section a carried section becomes: its own rows in the new frame, and the values of its own `NoFill`, `NoLine`, `NoSnap` and `NoQuickDrag`.
pub(super) fn section_of(rows: &[CRow], from: &Sect, frame: &Frame, ix: u32) -> Section {
    let mut section = flagged_section(ix, !from.flags.no_fill);
    for (name, on) in [("NoLine", from.flags.no_line), ("NoSnap", from.no_snap), ("NoQuickDrag", from.no_quick_drag)] {
        section.cells.insert(diacraft_doc::CellName::new(name), plain(if on { 1.0 } else { 0.0 }));
    }
    for (i, carried) in rows.iter().enumerate() {
        section.rows.push(row_of(carried, u32::try_from(i + 1).unwrap_or(u32::MAX), frame));
    }
    section
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/carry/tests.rs"]
mod tests;
