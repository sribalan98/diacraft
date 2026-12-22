//! The path rows walked the other way.

use diacraft_geom::GeomRow;
use kurbo::Point;

use crate::draw::shapeops::CRow;

// ------------------------------------------------------------------ the path

/// The geometry crate's rows as the path of a shape can be reversed: `Ellipse`, `InfiniteLine`, the spline rows and the relative Bezier rows are not carried over, and a
/// constructor that cannot be read is not guessed.
pub(super) fn reversible(rows: &[GeomRow]) -> bool {
    rows.iter().all(|row| match row {
        GeomRow::MoveTo { .. }
        | GeomRow::RelMoveTo { .. }
        | GeomRow::LineTo { .. }
        | GeomRow::RelLineTo { .. }
        | GeomRow::ArcTo { .. }
        | GeomRow::EllipticalArcTo { .. }
        | GeomRow::RelEllipticalArcTo { .. } => true,
        GeomRow::PolylineTo { polyline, .. } => polyline.is_some(),
        GeomRow::NurbsTo { nurbs, .. } => nurbs.is_some(),
        GeomRow::SplineStart { .. }
        | GeomRow::SplineKnot { .. }
        | GeomRow::RelCubBezTo { .. }
        | GeomRow::RelQuadBezTo { .. }
        | GeomRow::Ellipse { .. }
        | GeomRow::InfiniteLine { .. } => false,
    })
}

/// The point a row of a path ends at, for the rows [`reverse_rows`] carries over.
pub(super) fn end_of(row: &CRow) -> Option<Point> {
    match row {
        CRow::Move(to)
        | CRow::Line(to)
        | CRow::Arc { to, .. }
        | CRow::EllipticalArc { to, .. }
        | CRow::Polyline { to, .. }
        | CRow::Nurbs { to, .. } => Some(*to),
        CRow::Ellipse { .. } | CRow::Cubic { .. } | CRow::Quad { .. } | CRow::SplineStart { .. } | CRow::SplineKnot { .. } => None,
    }
}

/// One row of a path walked back to the point it started from (`back`).
fn reverse_row(row: &CRow, back: Point) -> Option<CRow> {
    Some(match row {
        CRow::Line(_) => CRow::Line(back),
        // The same arc seen from its other end bows to the other side of the way of travel.
        CRow::Arc { bow, .. } => CRow::Arc { to: back, bow: -bow },
        CRow::EllipticalArc { mid, angle, ratio, .. } => CRow::EllipticalArc { to: back, mid: *mid, angle: *angle, ratio: *ratio },
        CRow::Polyline { points, .. } => CRow::Polyline { to: back, points: points.iter().rev().copied().collect() },
        CRow::Nurbs { knots, last_knot, degree, points, .. } => super::reverse_nurbs(back, knots, *last_knot, *degree, points)?,
        CRow::Move(_) | CRow::Ellipse { .. } | CRow::Cubic { .. } | CRow::Quad { .. } | CRow::SplineStart { .. } | CRow::SplineKnot { .. } => {
            return None;
        }
    })
}

/// A path walked the other way: each run of rows (a `MoveTo` and what follows it) goes back from its last point to its first, and the runs go in the other order, so
/// the first row is the point the path ended at. `None` for a path with a row [`end_of`] does not know, or one that does not start with a `MoveTo`.
pub(super) fn reverse_rows(rows: &[CRow]) -> Option<Vec<CRow>> {
    let mut runs: Vec<(Point, Vec<&CRow>)> = Vec::new();
    for row in rows {
        match row {
            CRow::Move(at) => runs.push((*at, Vec::new())),
            other => runs.last_mut()?.1.push(other),
        }
    }
    let mut out: Vec<CRow> = Vec::with_capacity(rows.len());
    for (start, run) in runs.iter().rev() {
        let mut places: Vec<Point> = Vec::with_capacity(run.len() + 1);
        places.push(*start);
        for row in run {
            places.push(end_of(row)?);
        }
        out.push(CRow::Move(*places.last()?));
        for (i, row) in run.iter().enumerate().rev() {
            // The row `i` went from `places[i]` to `places[i + 1]`: walked back it ends where it began.
            out.push(reverse_row(row, *places.get(i)?)?);
        }
    }
    Some(out)
}
