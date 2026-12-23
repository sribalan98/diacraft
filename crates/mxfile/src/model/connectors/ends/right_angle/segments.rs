//! The bends of a route through its waypoints by legs level and upright by turns (S-R58 point 4): `orthogonalEdgeStyle` with waypoints and `segmentEdgeStyle`.

use super::{IN_LINE, Terminal};
use crate::read::geom::Pt;

/// The bends between `source` and `target` through `waypoints`, the ones within the box of a floating end left out from that end on.
pub(super) fn bends(source: &Terminal<'_, '_>, target: &Terminal<'_, '_>, waypoints: &[Pt]) -> Vec<Pt> {
    let mut bends = if waypoints.is_empty() { level(source, target) } else { through(source, target, waypoints) };
    if source.floating {
        let within = source.route_box();
        let first = bends.iter().position(|p| !within.holds(*p)).unwrap_or(bends.len());
        bends.drain(..first);
    }
    if target.floating {
        let within = target.route_box();
        let keep = bends.iter().rposition(|p| !within.holds(*p)).map_or(0, |last| last.saturating_add(1));
        bends.truncate(keep);
    }
    bends
}

/// `segmentEdgeStyle` with no waypoints: level from the source's centre, and when that misses the height of the target, turned in line with its centre.
fn level(source: &Terminal<'_, '_>, target: &Terminal<'_, '_>) -> Vec<Pt> {
    let (from, to) = (source.routing_centre(), target.route_box());
    if to.holds_y(from.y) { Vec::new() } else { vec![Pt { x: target.routing_centre().x, y: from.y }] }
}

/// The bends of the legs through `waypoints`: legs 1 and 2 run through the first, leg 3 through the second and so on, but for a first one at the very place of a fixed or a free
/// source, which leg 1 runs through alone. A leg that misses its shape gets one more leg from the shape's centre.
fn through(source: &Terminal<'_, '_>, target: &Terminal<'_, '_>, waypoints: &[Pt]) -> Vec<Pt> {
    let way = in_line(source, target, waypoints);
    let (Some(&first), Some(&last)) = (way.first(), way.last()) else { return Vec::new() };
    let (a, b) = (source.route_box(), target.route_box());
    let (from, to) = (source.routing_centre(), target.routing_centre());
    // Leg 1 runs through a waypoint at the source's own place, and the others number the legs as many times as there are.
    let own = usize::from(!source.floating && (first.x - source.at.x).abs() < IN_LINE && (first.y - source.at.y).abs() < IN_LINE);
    let others = way.len().saturating_sub(own);
    let odd = others % 2 == 1;
    let level_first = match (a.holds_y(first.y), a.holds_x(first.x)) {
        (true, false) => true,
        (false, true) => false,
        _ => match (b.holds_y(last.y), b.holds_x(last.x)) {
            (true, false) => !odd,
            (false, true) => odd,
            _ => true,
        },
    };
    let level = |leg: usize| (leg % 2 == 1) == level_first;
    let point = |leg: usize| way.get(leg.saturating_add(own).saturating_sub(2)).copied().unwrap_or(first);
    let mut bends = Vec::with_capacity(way.len().saturating_add(2));
    let lead = point(1);
    if level(1) && !a.holds_y(lead.y) {
        bends.push(Pt { x: from.x, y: lead.y });
    } else if !level(1) && !a.holds_x(lead.x) {
        bends.push(Pt { x: lead.x, y: from.y });
    }
    for leg in 1..=others {
        let (here, next) = (point(leg), point(leg.saturating_add(1)));
        bends.push(if level(leg) { Pt { x: next.x, y: here.y } } else { Pt { x: here.x, y: next.y } });
    }
    let end = others.saturating_add(1);
    if level(end) && !b.holds_y(last.y) {
        bends.push(Pt { x: to.x, y: last.y });
    } else if !level(end) && !b.holds_x(last.x) {
        bends.push(Pt { x: last.x, y: to.y });
    }
    bends
}

/// The waypoints as the legs take them: the first and the last moved in line with a fixed or a free end that they are less than 1 px off.
fn in_line(source: &Terminal<'_, '_>, target: &Terminal<'_, '_>, waypoints: &[Pt]) -> Vec<Pt> {
    let mut way = waypoints.to_vec();
    let snap = |p: &mut Pt, to: Pt| {
        if (p.x - to.x).abs() < 1.0 {
            p.x = to.x;
        }
        if (p.y - to.y).abs() < 1.0 {
            p.y = to.y;
        }
    };
    if let Some(p) = way.first_mut().filter(|_| !source.floating) {
        snap(p, source.at);
    }
    if let Some(p) = way.last_mut().filter(|_| !target.floating) {
        snap(p, target.at);
    }
    way
}
