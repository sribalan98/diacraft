//! A stroke's rows run the other way: a path drawn out from a vertex becomes the path that comes in to it.
//!
//! A stroke that goes on from the first vertex of a path is drawn from that vertex outward, and the path it joins runs the other way: the new far end is the path's new first point. The rows
//! are the ones the tools make, so a row is a line, an arc or the one curve of the Freeform tool (a chain of cubics written as a `NURBSTo` row, degree 3, every weight 1); any other row
//! has no turned form here and is left to the caller to refuse.

use kurbo::Point;

use super::edit::end_of;
use super::freeform::nurbs_row;
use crate::draw::shapeops::CRow;

/// The segments `rows` of a stroke that begins at `from`, as a path that begins where the stroke ends and runs back to `from`: a `Move` to the far end, then each segment turned round, the last
/// first. A line keeps its two points, an arc keeps its curve with the bow taken to the other side of the way round, and the curve of the Freeform tool is its chain of cubics turned round.
/// `None` for no segment, a row that is no segment, or a curve that is not the Freeform tool's.
pub(super) fn turned(from: Point, rows: &[CRow]) -> Option<Vec<CRow>> {
    let mut pens = Vec::with_capacity(rows.len());
    let mut pen = from;
    for row in rows {
        pens.push(pen);
        pen = end_of(row)?;
    }
    let mut out = Vec::with_capacity(rows.len() + 1);
    out.push(CRow::Move(pen));
    for (row, back) in rows.iter().zip(pens).rev() {
        out.push(match row {
            CRow::Line(_) => CRow::Line(back),
            CRow::Arc { bow, .. } => CRow::Arc { to: back, bow: -bow },
            CRow::Nurbs { .. } => nurbs_back(back, row)?,
            _ => return None,
        });
    }
    (out.len() > 1).then_some(out)
}

/// The curve `row` (a `NURBSTo` row of the Freeform tool that begins at `from`) as the same curve run from its end back to `from`.
fn nurbs_back(from: Point, row: &CRow) -> Option<CRow> {
    let CRow::Nurbs { to, degree, points, .. } = row else { return None };
    if *degree != 3.0 || points.iter().any(|(_, _, weight)| *weight != 1.0) {
        return None;
    }
    let mut controls: Vec<Point> = Vec::with_capacity(points.len() + 2);
    controls.push(from);
    controls.extend(points.iter().map(|(p, _, _)| *p));
    controls.push(*to);
    if controls.len() < 4 || !(controls.len() - 1).is_multiple_of(3) {
        return None;
    }
    controls.reverse();
    let cubics: Vec<[Point; 4]> = controls.windows(4).step_by(3).filter_map(|w| <[Point; 4]>::try_from(w).ok()).collect();
    nurbs_row(&cubics)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/pen/reverse/tests.rs"]
mod tests;
