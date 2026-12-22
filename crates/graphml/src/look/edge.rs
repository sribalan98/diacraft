//! The look of an edge.

use diacraft_container::xml::El;

use super::{EdgeLook, Line, Path, kind, line, measure};
use crate::arrow::{USUAL, mark};
use crate::budget::Budget;
use crate::error::Error;
use crate::limits::MAX_POINTS_EACH;
use crate::notes::{Notes, class};
use crate::ns::At;
use crate::value::flag;

/// Reads the look `drawn` gives an edge, and the labels it has: `None` when it has no element for one.
pub(crate) fn read<'a>(drawn: &At<'a>, budget: &mut Budget, notes: &mut Notes) -> Result<(EdgeLook, Option<Vec<&'a El>>), Error> {
    let mut look = EdgeLook { path: None, line: Line::USUAL, marks: None };
    let mut labels = Vec::new();
    let mut is_smoothed = false;
    for child in drawn.looks() {
        let child = child?;
        match child.name() {
            "Path" if look.path.is_none() => look.path = path(&child, budget, notes)?,
            "LineStyle" => look.line = line(&child, notes),
            "Arrows" => look.marks = Some((arrow(&child, "source", notes), arrow(&child, "target", notes))),
            "EdgeLabel" => labels.push(child.el),
            "BendStyle" => is_smoothed = child.attr("smoothed").and_then(flag) == Some(true),
            _ => {}
        }
    }
    let name = drawn.name();
    let has_bends = look.path.as_ref().is_some_and(|path| !path.points.is_empty());
    match name {
        "PolyLineEdge" if !(is_smoothed && has_bends) => {}
        "PolyLineEdge" | "ArcEdge" | "BezierEdge" | "SplineEdge" | "QuadCurveEdge" => notes.add(class::EDGE_CURVE_APPROXIMATED, name),
        _ => notes.add(class::SHAPE_APPROXIMATED, kind(drawn)),
    }
    Ok((look, (!labels.is_empty()).then_some(labels)))
}

/// The path `el` gives. `None` for one with more points than an edge may have, which is counted.
fn path(el: &At<'_>, budget: &mut Budget, notes: &mut Notes) -> Result<Option<Path>, Error> {
    let mut points: Vec<&El> = Vec::new();
    for child in el.looks() {
        let child = child?;
        if child.name() == "Point" {
            points.push(child.el);
        }
    }
    budget.points(points.len())?;
    if points.len() > MAX_POINTS_EACH {
        notes.invalid("Path", &format!("{} points", points.len()));
        return Ok(None);
    }
    let mut end = |name: &str| measure(el.el, name, notes).unwrap_or(0.0);
    let (source, target) = ((end("sx"), end("sy")), (end("tx"), end("ty")));
    let mut found = Path { source, target, points: Vec::with_capacity(points.len()) };
    for point in points {
        // A point that is no place is passed over, and the path goes on to the next.
        let place = (measure(point, "x", notes), measure(point, "y", notes));
        if let (Some(x), Some(y)) = place {
            found.points.push((x, y));
        }
    }
    Ok(Some(found))
}

/// The mark at the end `name`.
fn arrow(el: &At<'_>, name: &str, notes: &mut Notes) -> u8 {
    let Some(kind) = el.attr(name) else { return 0 };
    match mark(kind) {
        Some((mark, is_same_kind)) => {
            if !is_same_kind {
                notes.add(class::ARROW_APPROXIMATED, kind);
            }
            mark
        }
        None => {
            notes.invalid(name, kind);
            USUAL
        }
    }
}
