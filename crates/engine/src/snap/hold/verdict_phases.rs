//! The phases of the verdict on a hold after an edit wrote a shape's pose.

use std::collections::HashMap;

use diacraft_doc::{ShapeRef, SheetRef};

use super::super::page::is_point;
use super::super::{Anchor, Axis};
use super::{Form, ON_LINE, RowCells, Verdict, axis_of, line_of, no_turn, place_of, via_of};
use crate::draw::{Pose, Reader};

/// The box, unturned, in the parent's frame (the page's), its size and the page's scale.
pub(super) struct Unturned {
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    k: f64,
}

/// Turned by a half turn, the box is where the forms put it only when the pin is in its middle (a size that is not a number is no middle).
pub(super) fn half_turn_placed(pose: &Pose, w: f64, h: f64, k: f64) -> bool {
    let in_middle = (pose.loc.0 - w / 2.0).abs() <= ON_LINE * k && (pose.loc.1 - h / 2.0).abs() <= ON_LINE * k;
    no_turn(pose.angle) || in_middle
}

/// The box, unturned, in the parent's frame (the page's), and where on it the glued cell is.
pub(super) fn unturned_box(pose: &Pose, w: f64, h: f64, k: f64) -> Unturned {
    Unturned { x0: pose.pin.0 - pose.loc.0, y0: pose.pin.1 - pose.loc.1, w, h, k }
}

/// A cell glued by a connection point is on its line when that point is.
pub(super) fn on_its_lines(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    rows: &RowCells,
    guides: &HashMap<u32, ShapeRef>,
    unturned: &Unturned,
    broken: &[Axis],
) -> bool {
    let points = match sheet {
        SheetRef::Shape(at) if rows.keys().any(|cell| via_of(reader, sheet, cell).is_some()) => reader.connection_points(at),
        _ => Vec::new(),
    };
    let on_its_line = |cell: &'static str, guide: u32| {
        let Some((axis, anchor)) = place_of(cell) else { return false };
        let (low, size) = if axis == Axis::X { (unturned.x0, unturned.w) } else { (unturned.y0, unturned.h) };
        let edge = match (anchor, via_of(reader, sheet, cell)) {
            (_, Some(n)) => match points.iter().find(|p| p.index.saturating_add(1) == n) {
                Some(p) => {
                    if axis == Axis::X {
                        p.x
                    } else {
                        p.y
                    }
                }
                None => return false,
            },
            (Anchor::Low, None) => low,
            (Anchor::Middle, None) => low + size / 2.0,
            (Anchor::High, None) => low + size,
            (Anchor::Point, None) => return false,
        };
        line_of(reader, guides, guide, axis).is_some_and(|line| (edge - line).abs() <= ON_LINE * unturned.k)
    };
    for axis in broken {
        match glued_on(rows, *axis) {
            Some((cell, guide)) if on_its_line(cell, guide) => {}
            Some(_) => return false,
            // The free axis of a hold to one guide: its middle cell has no row.
            None if rows.len() == 1 => {}
            None => return false,
        }
    }
    true
}

/// The value a renewed cell holds: its own, and for one glued by a point the place of the shape's edge, which is where the point is off the line.
pub(super) fn renewed_verdict(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    rows: &RowCells,
    guides: &HashMap<u32, ShapeRef>,
    unturned: &Unturned,
) -> Verdict {
    let value = |cell: &str| match (via_of(reader, sheet, cell), axis_of(cell)) {
        (Some(_), Some(Axis::X)) => unturned.x0,
        (Some(_), Some(Axis::Y)) => unturned.y0,
        _ => reader.number(sheet, cell),
    };
    let via = |cell: &str| via_of(reader, sheet, cell);
    match (rows.len(), glued_on(rows, Axis::X), glued_on(rows, Axis::Y)) {
        (1, Some((glued, guide)), None) | (1, None, Some((glued, guide))) => {
            Verdict::Renew(Form::One { glued, guide, value: value(glued), via: via(glued) })
        }
        (2, Some((xc, upright)), Some((yc, level))) if upright == level && guides.get(&upright).is_some_and(|at| is_point(reader, at)) => {
            Verdict::Renew(Form::Point { guide: upright, x: (xc, value(xc)), y: (yc, value(yc)) })
        }
        (2, Some((xc, upright)), Some((yc, level))) => {
            Verdict::Renew(Form::Crossing { x: (xc, upright, value(xc)), y: (yc, level, value(yc)), via: [via(xc), via(yc)] })
        }
        _ => Verdict::Release,
    }
}

fn glued_on(rows: &RowCells, axis: Axis) -> Option<(&'static str, u32)> {
    rows.iter().find(|(cell, _)| axis_of(cell) == Some(axis)).map(|(cell, guide)| (*cell, *guide))
}
