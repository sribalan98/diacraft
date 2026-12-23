//! The rows of a connector's route: a path of segments, in the connector's own frame, as `Geometry` rows.
//!
//! Every route DiaCraft writes goes through [`rows`]: the plain polyline (`MoveTo`, then `LineTo`), the curve of a curved connector (`MoveTo`, then one
//! `NURBSTo`), and the rows of a line jump (`ArcTo`, a `MoveTo` for a gap, `PolylineTo`). The cells are constants, as the files hold them
//! (no formula on `X`, `Y` or `A` of a jump's `ArcTo`, `U` `DL` on `A`; `E` is the
//! constructor with plain numbers, `U` `NURBS`), except the last row's `X` of a route that was edited by hand, which follows `Width` as the last row of
//! a file's fixed route does (`edit_foreign.rs`).

pub(in crate::draw) mod cubic;

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Value};

use crate::draw::route::P;
use crate::stencil::number_text;

/// The unit of the cell `A` of an `ArcTo` jump row in the files (drawing units).
pub(in crate::draw) const BOW_UNIT: &str = "DL";

/// One segment of a path. The pen starts at the first, a [`Seg::Move`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Seg {
    /// `MoveTo`: the pen goes to the point without drawing (the start of a path, and the gap of a jump).
    Move(P),
    /// `LineTo`.
    Line(P),
    /// `ArcTo` to a point; `bow` is `A`, the height of the arc above its chord (half the chord for a semicircle), negative to the left of the way the pen
    /// goes.
    Arc { to: P, bow: f64 },
    /// `PolylineTo`: the points on the way to `to`, which is `X` and `Y`; `via` is the constructor `POLYLINE` in `A`.
    Poly { to: P, via: Vec<P> },
    /// `NURBSTo`: a cubic spline, clamped, from the pen through the control points `via` (the pen is the first control point) to `to`, which is the
    /// last. Needs at least two `via`; its knots are those of a connector's cubic ([`cubic::knots`]).
    Spline { to: P, via: Vec<P> },
}

pub(in crate::draw) fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

pub(in crate::draw) fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

pub(in crate::draw) fn put(row: &mut Row, name: &str, cell: Cell) {
    row.cells.insert(CellName::new(name), cell);
}

/// The `POLYLINE(1, 1, x1, y1, ...)` text: lengths in the shape's own units and not shares of its box.
pub(in crate::draw) fn polyline_text(via: &[P]) -> String {
    let mut text = String::from("POLYLINE(1,1");
    for p in via {
        text.push(',');
        text.push_str(&number_text(p.0));
        text.push(',');
        text.push_str(&number_text(p.1));
    }
    text.push(')');
    text
}

/// A formula that adds `coefficient * reference` over `terms`, those whose coefficient is not 0; `None` when there are none.
pub(in crate::draw) fn sum_of(terms: &[(f64, &str)]) -> Option<String> {
    let mut formula = String::new();
    for (k, reference) in terms {
        let k_text = number_text(*k);
        if k_text == "0" {
            continue;
        }
        let (sign, size) = k_text.strip_prefix('-').map_or(("+", k_text.as_str()), |m| ("-", m));
        if !formula.is_empty() || sign == "-" {
            formula.push_str(sign);
        }
        formula.push_str(reference);
        if size != "1" {
            formula.push('*');
            formula.push_str(size);
        }
    }
    (!formula.is_empty()).then_some(formula)
}

/// The `NURBS(...)` constructor and the cells `A`, `B`, `C`, `D` of the cubic spline whose control points are `control` (the pen, the middle ones and the end): `A` the second-to-last
/// listed knot, `B` the last weight, `C` the first knot, `D` the first weight.
fn spline_cells(row: &mut Row, control: &[P]) {
    let knots = cubic::knots(control);
    let knot = |place: usize| knots.get(place).copied().unwrap_or(0.0);
    let n = control.len();
    let mut text = format!("NURBS({},3,1,1", number_text(knot(n)));
    for (place, p) in control.iter().enumerate().skip(1).take(n.saturating_sub(2)) {
        text.push_str(&format!(",{},{},{},1", number_text(p.0), number_text(p.1), number_text(knot(place))));
    }
    text.push(')');
    put(row, "A", plain(knot(n.saturating_sub(1))));
    put(row, "B", plain(1.0));
    put(row, "C", plain(knot(0)));
    put(row, "D", plain(1.0));
    put(row, "E", Cell::constant(Value::from_text(&text)).with_unit("NURBS"));
}

/// The rows of a path, numbered from 1. With `follow_width` the last row's `X` is `Width*1`, as the last row of a fixed route in a file is: the end
/// of the route stays on the end of the connector when the connector's ends move and its rows do not.
pub(crate) fn rows(segs: &[Seg], follow_width: bool) -> Vec<Arc<Row>> {
    let last = segs.len().saturating_sub(1);
    // Where the pen stands before each segment: the first control point of a spline.
    let mut pen = (0.0, 0.0);
    segs.iter()
        .enumerate()
        .map(|(i, seg)| {
            let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
            let (kind, to) = match seg {
                Seg::Move(p) => ("MoveTo", *p),
                Seg::Line(p) => ("LineTo", *p),
                Seg::Arc { to, .. } => ("ArcTo", *to),
                Seg::Poly { to, .. } => ("PolylineTo", *to),
                Seg::Spline { to, .. } => ("NURBSTo", *to),
            };
            let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
            let x = if follow_width && i == last && i > 0 {
                Cell::with_formula("Width*1", Some(Value::from_text(&number_text(to.0)))).with_unit("IN")
            } else {
                length(to.0)
            };
            put(&mut row, "X", x);
            put(&mut row, "Y", length(to.1));
            match seg {
                Seg::Arc { bow, .. } => put(&mut row, "A", plain(*bow).with_unit(BOW_UNIT)),
                Seg::Poly { via, .. } => put(&mut row, "A", Cell::constant(Value::from_text(&polyline_text(via))).with_unit("POLYLINE")),
                Seg::Spline { via, .. } => {
                    let control: Vec<P> = std::iter::once(pen).chain(via.iter().copied()).chain(std::iter::once(to)).collect();
                    spline_cells(&mut row, &control);
                }
                Seg::Move(_) | Seg::Line(_) => {}
            }
            pen = to;
            Arc::new(row)
        })
        .collect()
}

/// The polyline path through points: a `MoveTo` and a `LineTo` for each of the rest.
pub(crate) fn polyline(points: &[P]) -> Vec<Seg> {
    points.iter().enumerate().map(|(i, p)| if i == 0 { Seg::Move(*p) } else { Seg::Line(*p) }).collect()
}

/// The path of a curved connector along the right-angle `route`: the cubic along its corners ([`cubic::control_points`]).
pub(crate) fn curve(route: &[P]) -> Vec<Seg> {
    curve_through(&cubic::control_points(route))
}

/// The path of the cubic whose control points are `control`: it starts on the first and ends on the last. Two points, as a route of no length has, are one straight line.
pub(crate) fn curve_through(control: &[P]) -> Vec<Seg> {
    match cubic::polygon(control).as_slice() {
        [] => Vec::new(),
        [only] => vec![Seg::Move(*only)],
        [first, last] => vec![Seg::Move(*first), Seg::Line(*last)],
        [first, via @ .., last] => vec![Seg::Move(*first), Seg::Spline { to: *last, via: via.to_vec() }],
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/rows/tests.rs"]
mod tests;
