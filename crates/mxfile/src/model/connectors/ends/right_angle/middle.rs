//! The bends of a route with a middle leg (S-R58 point 3): `elbowEdgeStyle`, `sideToSideEdgeStyle` and `topToBottomEdgeStyle`.

use super::{IN_LINE, Terminal};
use crate::read::geom::{Pt, Rect};

/// The bends between `source` and `target`, through the first waypoint `waypoint` alone. `top_to_bottom` is the way the style asks for, and `overruled` lets the waypoint, or two
/// shapes that just touch, change it.
pub(super) fn bends(source: &Terminal<'_, '_>, target: &Terminal<'_, '_>, waypoint: Option<Pt>, top_to_bottom: bool, overruled: bool) -> Vec<Pt> {
    let top_to_bottom = match (source.tgt, target.tgt) {
        (Some(a), Some(b)) if overruled => chosen(a.rect, b.rect, waypoint, top_to_bottom),
        _ => top_to_bottom,
    };
    let (a, b) = ((source.route_box(), source.routing_centre()), (target.route_box(), target.routing_centre()));
    if top_to_bottom {
        let turn = |p: Pt| Pt { x: p.y, y: p.x };
        let turned = |(r, centre): (Rect, Pt)| (Rect { x: r.y, y: r.x, width: r.height, height: r.width }, turn(centre));
        side_to_side(turned(a), turned(b), waypoint.map(turn)).into_iter().map(turn).collect()
    } else {
        side_to_side(a, b, waypoint)
    }
}

/// Which way a route between two shapes runs: a waypoint left or right of the box round both gives side to side, one only above or below it top to bottom; with no waypoint,
/// shapes whose sides just touch give the other way; else `asked`.
fn chosen(a: Rect, b: Rect, waypoint: Option<Pt>, asked: bool) -> bool {
    let near = |x: f64, y: f64| (x - y).abs() < IN_LINE;
    match waypoint {
        Some(p) => {
            if p.x < a.x.min(b.x) || p.x > a.right().max(b.right()) {
                false
            } else if p.y < a.y.min(b.y) || p.y > a.bottom().max(b.bottom()) {
                true
            } else {
                asked
            }
        }
        None if near(a.right(), b.x) || near(b.right(), a.x) => true,
        None if near(a.bottom(), b.y) || near(b.bottom(), a.y) => false,
        None => asked,
    }
}

/// The bends of a route whose middle leg is upright, between two boxes each with the centre its outer leg is level with.
fn side_to_side((a, from): (Rect, Pt), (b, to): (Rect, Pt), waypoint: Option<Pt>) -> Vec<Pt> {
    let middle = waypoint.map_or_else(|| ((a.x.max(b.x) + a.right().min(b.right())) * 0.5 + 0.5).floor(), |p| p.x);
    let level = |r: Rect, centre: Pt| waypoint.filter(|p| r.holds_y(p.y)).map_or(centre.y, |p| p.y);
    let outside = |p: &Pt| !a.holds(*p) && !b.holds(*p);
    let mut bends: Vec<Pt> = [Pt { x: middle, y: level(a, from) }, Pt { x: middle, y: level(b, to) }].into_iter().filter(outside).collect();
    if bends.is_empty() {
        // Both are within a box: one bend goes on the middle leg, level with the waypoint unless that is within a box too, or else between the two shapes.
        let level = match waypoint {
            Some(p) => Some(p.y).filter(|y| outside(&Pt { x: middle, y: *y })),
            None => Some((a.y.max(b.y) + a.bottom().min(b.bottom())) * 0.5),
        };
        bends.extend(level.map(|y| Pt { x: middle, y }));
    }
    // Two bends at one place are one.
    bends.dedup_by(|a, b| (a.x - b.x).abs() < IN_LINE && (a.y - b.y).abs() < IN_LINE);
    bends
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/mxfile/src/model/connectors/ends/right_angle/middle/tests.rs"]
mod tests;
