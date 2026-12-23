//! The way of a connector along the lane that a layout kept for it past the shapes between its two ends (`diacraft_layout::layout_lanes`).
//!
//! The lane says where there is room. The way through it leaves the first end and reaches the last as they face, and takes as few lines of the lane as stay clear of the shapes, so that
//! places of the layout that are a hair apart make no bend.

mod lanes;

pub(in crate::draw) use lanes::Lanes;

use diacraft_layout::Lane;
use diacraft_route::{Point, Rect};

use super::{Asked, Field, P, crosses_glued};
use crate::draw::route::{self as first_try, Dir};
use crate::draw::style::PathStyle;

/// The most lines of a lane that are looked at. A connector past more layers than this on as many lines goes round by the router.
const MAX_LINES: usize = 24;

/// Two places nearer than this are one.
const SAME: f64 = 1.0e-9;

/// One line of a lane: its place across the flow, and where it begins and ends along it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    across: f64,
    from: f64,
    to: f64,
}

/// Which page axis the flow of a lane runs along.
#[derive(Clone, Copy, Debug)]
struct Flow {
    is_level: bool,
}

impl Flow {
    /// `p` as (along, across), or back.
    fn turned(self, p: P) -> P {
        if self.is_level { p } else { (p.1, p.0) }
    }

    /// Which way along the flow `dir` goes: 1, -1, or `None` across it.
    fn along(self, dir: Dir) -> Option<f64> {
        let (along, _) = self.turned(dir.vector());
        (along != 0.0).then_some(along)
    }
}

/// The way of the connector through `lane`. `None` when the lane does not lead from one end to the other as they face, or meets a shape.
pub(super) fn through(field: &mut Field<'_, '_>, asked: &Asked<'_>, lane: &Lane) -> Option<Vec<P>> {
    let (&begin, &end) = (asked.path.first()?, asked.path.last()?);
    let (first, second) = (lane.corners.first()?, lane.corners.get(1)?);
    let flow = Flow { is_level: (first.1 - second.1).abs() < SAME };
    let (b, e) = (flow.turned(begin), flow.turned(end));
    let lines = lines_of(&lane.corners, flow)?;
    let room = lane.label.map(|label| flow.turned(label)).and_then(|label| lines.iter().position(|line| holds(line, label)));
    let lines = match room {
        Some(at) => with_room(field, &lines, at, flow)?,
        None => fewest(field, &lines, flow, &[b.1, e.1])?,
    };
    let corners = if asked.style == PathStyle::Straight { bent(b, e, &lines) } else { square(b, e, &lines, flow, asked)? };
    let corners: Vec<P> = corners.into_iter().map(|p| flow.turned(p)).collect();
    let is_square = asked.style != PathStyle::Straight;
    let is_bad = field.meets(&corners) || crosses_glued(&corners, asked) || (is_square && first_try::flaws(&corners) > 0);
    (!is_bad).then_some(corners)
}

/// The lines of a lane whose corners are `lane`. `None` for more than [`MAX_LINES`].
fn lines_of(lane: &[P], flow: Flow) -> Option<Vec<Line>> {
    let mut lines: Vec<Line> = Vec::new();
    for pair in lane.chunks(2) {
        let &[a, b] = pair else { return None };
        let ((from, across), (to, _)) = (flow.turned(a), flow.turned(b));
        lines.push(Line { across, from, to });
    }
    (lines.len() <= MAX_LINES).then_some(lines)
}

/// Whether `line` runs through `at` (along, across).
fn holds(line: &Line, at: P) -> bool {
    (line.across - at.1).abs() < SAME && line.from.min(line.to) <= at.0 && at.0 <= line.from.max(line.to)
}

/// As few lines as lead past the shapes where `lines` do, line `room`, which has the room of the label, among them.
fn with_room(field: &mut Field<'_, '_>, lines: &[Line], room: usize, flow: Flow) -> Option<Vec<Line>> {
    let (before, after) = lines.split_at_checked(room)?;
    let whole = Line { across: after.first()?.across, from: lines.first()?.from, to: lines.last()?.to };
    if is_clear(field, whole, flow) {
        return Some(vec![whole]);
    }
    let mut out = if before.is_empty() { Vec::new() } else { fewest(field, before, flow, &[])? };
    out.extend(each_as_far_as_clear(field, after, flow)?);
    Some(out)
}

/// As few lines as lead past the shapes where `lines` do: one at a place of `first`, or at a place of the lane, or else each line as far as it is clear.
fn fewest(field: &mut Field<'_, '_>, lines: &[Line], flow: Flow, first: &[f64]) -> Option<Vec<Line>> {
    let (from, to) = (lines.first()?.from, lines.last()?.to);
    let middle = lines.get(lines.len() / 2)?.across;
    for across in first.iter().copied().chain([middle]).chain(lines.iter().map(|line| line.across)) {
        let whole = Line { across, from, to };
        if is_clear(field, whole, flow) {
            return Some(vec![whole]);
        }
    }
    each_as_far_as_clear(field, lines, flow)
}

/// Each of `lines` from the first, drawn on over the next ones while it is clear there.
fn each_as_far_as_clear(field: &mut Field<'_, '_>, lines: &[Line], flow: Flow) -> Option<Vec<Line>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&line) = lines.get(at) {
        let mut reach = at;
        for (next, further) in lines.iter().enumerate().skip(at + 1) {
            if !is_clear(field, Line { to: further.to, ..line }, flow) {
                break;
            }
            reach = next;
        }
        out.push(Line { to: lines.get(reach)?.to, ..line });
        at = reach + 1;
    }
    Some(out)
}

/// Whether a line keeps half the clearance from every shape.
fn is_clear(field: &mut Field<'_, '_>, line: Line, flow: Flow) -> bool {
    let [a, b] = [line.from, line.to].map(|along| flow.turned((along, line.across)));
    let margin = field.clearance() / 2.0;
    let window = Rect::of(Point::new(a.0, a.1), Point::new(b.0, b.1)).grown(margin, margin);
    let query = field.scene.obstacles().query(&window, field.work);
    let meets = |r: &Rect| r.x0 < window.x1 && r.x1 > window.x0 && r.y0 < window.y1 && r.y1 > window.y0;
    !query.cut && !query.hits.iter().any(|o| !field.exempt.contains(&o.id) && meets(&o.rect))
}

/// The corners of a straight connector from `b` to `e` that bends where it comes to the lane and where it leaves it, along the flow.
fn bent(b: P, e: P, lines: &[Line]) -> Vec<P> {
    let on_lines = lines.iter().flat_map(|line| [(line.from, line.across), (line.to, line.across)]);
    first_try::tidy_all(std::iter::once(b).chain(on_lines).chain([e]).collect())
}

/// The level and upright legs from `b` to `e` along `lines`, along the flow. `None` when an end faces away from the lane.
fn square(b: P, e: P, lines: &[Line], flow: Flow, asked: &Asked<'_>) -> Option<Vec<P>> {
    let (first, last) = (lines.first()?, lines.last()?);
    let [from, to] = asked.ends;
    let mut corners = vec![b];
    corners.push(join(b, from.dir, (first.from, first.across), flow)?);
    for line in lines {
        corners.extend([(line.from, line.across), (line.to, line.across)]);
    }
    corners.push(join(e, to.dir, (last.to, last.across), flow)?);
    corners.push(e);
    Some(first_try::tidy_all(corners))
}

/// The corner between an end at `at`, which leaves by `dir`, and the end `lane` of the lane: out along the flow to where the lane begins, or across it to the lane's line. `None` when the
/// end faces the other way.
fn join(at: P, dir: Option<Dir>, lane: P, flow: Flow) -> Option<P> {
    let Some(dir) = dir else { return Some((lane.0, at.1)) };
    match flow.along(dir) {
        Some(way) => ((lane.0 - at.0) * way > SAME).then_some((lane.0, at.1)),
        None => {
            let (_, way) = flow.turned(dir.vector());
            ((lane.1 - at.1) * way > SAME).then_some((at.0, lane.1))
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/obstacle_detour/lane/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/route/obstacle_detour/lane/kani_proofs.rs"]
mod kani_proofs;
