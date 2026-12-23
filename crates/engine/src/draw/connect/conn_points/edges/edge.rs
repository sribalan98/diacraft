//! An edge of a shape's outline, in the shape's own frame.

use diacraft_geom::kurbo::{ParamCurve, ParamCurveArclen, ParamCurveDeriv, ParamCurveNearest, PathSeg, Point, Rect, Vec2};

use super::{EdgeKind, LENGTH_ACCURACY, OutlineWork, Piece, Skip, TIE, is_line, piece_len, seg_box, tangent};

/// The most points a `Edge::sample` gives, for a window to pick and draw an edge by.
pub const MAX_PATH_POINTS: usize = 32;

/// A tangent shorter than this share of the section's extent has no direction (the derivative of a cubic that stops at an end).
const NO_DIRECTION: f64 = 1.0e-12;

/// An edge of a shape's outline, in the shape's own frame.
#[derive(Clone, Debug)]
pub(crate) struct Edge {
    /// Its number, from 0.
    pub number: u32,
    pub kind: EdgeKind,
    /// The `IX` of the `Geometry` section it comes from (`Geometry<IX + 1>` is the reference's spelling), if the section has one.
    pub section_ix: Option<u32>,
    /// The first and last row (their `IX`, or their place in a section keyed by name) that drew it.
    pub rows: (u32, u32),
    /// How many steps it draws.
    pub steps: usize,
    /// Its length in the shape's own units.
    pub length: f64,
    /// The `IX` (or place) of the last row of the draw before the one this edge came from: the row that set the pen it starts from.
    pub pen_row: Option<u32>,
    /// The index of the edge's first step in the draw of its row (the piece of a `PolylineTo`).
    pub step: u32,
    /// The signed area of the run the edge is in when the run ends where it began (positive when it turns counterclockwise), `None` for an open run: which side is outside.
    pub run_area: Option<f64>,
    pub(super) pieces: Vec<Piece>,
    /// The box round every piece's control points.
    pub(super) bounds: Rect,
    /// The accuracy lengths and places are worked out to: a tiny share of the section's extent.
    pub(super) accuracy: f64,
}

/// A place on an edge: where, and which way the edge runs there (a unit vector, where it has a direction).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    pub point: Point,
    pub tangent: Option<Vec2>,
}

/// The nearest place of an edge to a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Near {
    pub distance: f64,
    /// How far along the edge, in its own length.
    pub along: f64,
}

impl Edge {
    pub(crate) fn is_closed(&self) -> bool {
        self.kind == EdgeKind::Closed
    }

    /// Where the edge starts: the first point drawn.
    pub(crate) fn start(&self) -> Point {
        self.pieces.first().map_or(Point::ORIGIN, |p| p.seg.start())
    }

    /// Where the edge ends: its start again for a closed edge.
    pub(crate) fn end(&self) -> Point {
        self.pieces.last().map_or(Point::ORIGIN, |p| p.seg.end())
    }

    /// The place `along` the edge, clamped to it, and which way the edge runs there. A curved piece costs an arc call.
    pub(crate) fn place_at(&self, along: f64, work: &mut OutlineWork) -> Result<Place, Skip> {
        let along = if along.is_finite() { along.clamp(0.0, self.length) } else { 0.0 };
        let index = self.pieces.partition_point(|p| p.start + p.len < along);
        let Some(piece) = self.pieces.get(index).or_else(|| self.pieces.last()) else { return Ok(Place { point: Point::ORIGIN, tangent: None }) };
        let floor = NO_DIRECTION * self.accuracy / LENGTH_ACCURACY;
        let local = (along - piece.start).clamp(0.0, piece.len);
        if piece.len <= 0.0 {
            return Ok(Place { point: piece.seg.start(), tangent: tangent(&piece.seg, true, floor) });
        }
        let t = if is_line(&piece.seg) {
            local / piece.len
        } else {
            work.charge_arcs(1)?;
            piece.seg.inv_arclen(local, self.accuracy).clamp(0.0, 1.0)
        };
        Ok(Place { point: piece.seg.eval(t), tangent: tangent_at(&piece.seg, t, floor) })
    }

    /// The place `along` the edge, clamped to it. A curved piece costs an arc call.
    pub(crate) fn point_at(&self, along: f64, work: &mut OutlineWork) -> Result<Point, Skip> {
        self.place_at(along, work).map(|place| place.point)
    }

    /// Where `along` the edge falls as a path function counts it: the segment (the drawn row, from 1, moves left out) and the share of that row's length, by arc length:
    /// `POINTALONGPATH(Geometry<s>.Path, <share>, 0, <segment>)`. A place on the join of two rows is the end of the earlier. `None` for a
    /// segment of no length.
    pub(crate) fn segment_place(&self, along: f64) -> Option<(u32, f64)> {
        let along = if along.is_finite() { along.clamp(0.0, self.length) } else { 0.0 };
        let from = self.pieces.partition_point(|p| p.start + p.len < along);
        // Pieces of no length are never chosen, as the path walk never chooses them.
        let live = |k: &usize| self.pieces.get(*k).is_some_and(|p| p.len > 0.0);
        let at = (from..self.pieces.len()).find(live).or_else(|| (0..from).rev().find(live))?;
        let segment = self.pieces.get(at)?.segment;
        let mut first = at;
        while first > 0 && self.pieces.get(first - 1).is_some_and(|p| p.segment == segment) {
            first -= 1;
        }
        let start = self.pieces.get(first)?.start;
        let len: f64 = self.pieces.get(first..)?.iter().take_while(|p| p.segment == segment).map(|p| p.len).sum();
        (len > 0.0 && len.is_finite()).then(|| (segment, ((along - start) / len).clamp(0.0, 1.0)))
    }

    /// `count` places along the edge at equal lengths, for a window to pick and draw the edge by: both ends of an open edge, and the places `i / count` of a closed
    /// one (which the window joins to the first). A straight edge gives its two ends.
    #[expect(clippy::cast_precision_loss, reason = "count is clamped to 2 to MAX_PATH_POINTS (32), exact in f64")]
    pub(crate) fn sample(&self, count: usize, work: &mut OutlineWork) -> Result<Vec<Point>, Skip> {
        let count = count.clamp(2, MAX_PATH_POINTS);
        if self.kind == EdgeKind::Straight {
            return Ok(vec![self.start(), self.end()]);
        }
        let divisor = if self.is_closed() { count } else { count - 1 };
        (0..count).map(|i| self.point_at(self.length * (i as f64) / (divisor as f64), work)).collect()
    }

    /// The place of the edge nearest `p`, when it is within `within` of it. The edge's box and each piece's are tried first; every piece visited is an arc call.
    pub(crate) fn nearest_within(&self, p: Point, within: f64, work: &mut OutlineWork) -> Result<Option<Near>, Skip> {
        if !near_box(&self.bounds, p, within) {
            return Ok(None);
        }
        let mut best: Option<(f64, usize, f64)> = None;
        for (i, piece) in self.pieces.iter().enumerate() {
            work.charge_arcs(1)?;
            let reach = best.map_or(within, |(d, _, _)| d.min(within));
            if !near_box(&seg_box(&piece.seg), p, reach) {
                continue;
            }
            let (t, distance) = nearest_on(&piece.seg, p, self.accuracy);
            if !distance.is_finite() || distance > within {
                continue;
            }
            if best.is_none_or(|(d, _, _)| distance < d - TIE) {
                best = Some((distance, i, t));
            }
        }
        let Some((distance, i, t)) = best else { return Ok(None) };
        let Some(piece) = self.pieces.get(i) else { return Ok(None) };
        let along = if is_line(&piece.seg) {
            piece.start + t * piece.len
        } else {
            work.charge_arcs(1)?;
            piece.start + piece_len(&piece.seg.subsegment(0.0..t), self.accuracy).min(piece.len)
        };
        Ok(Some(Near { distance, along }))
    }
}

/// Whether `p` is within `reach` of the box (the box grown by `reach` on every side, its edges included).
fn near_box(r: &Rect, p: Point, reach: f64) -> bool {
    p.x >= r.x0 - reach && p.x <= r.x1 + reach && p.y >= r.y0 - reach && p.y <= r.y1 + reach
}

/// The place on a piece nearest `p`: its parameter and its distance.
fn nearest_on(seg: &PathSeg, p: Point, accuracy: f64) -> (f64, f64) {
    match seg {
        PathSeg::Line(l) => {
            let d = l.p1 - l.p0;
            let len2 = d.hypot2();
            let t = if len2 > 0.0 { ((p - l.p0).dot(d) / len2).clamp(0.0, 1.0) } else { 0.0 };
            (t, p.distance(l.p0 + d * t))
        }
        curve => {
            let near = curve.nearest(p, accuracy);
            (near.t.clamp(0.0, 1.0), near.distance_sq.max(0.0).sqrt())
        }
    }
}

/// The unit direction of a piece at the parameter `t`: its derivative there, and where that has no length the direction at the nearer end.
fn tangent_at(seg: &PathSeg, t: f64, floor: f64) -> Option<Vec2> {
    let d = match seg {
        PathSeg::Line(l) => l.p1 - l.p0,
        PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
        PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
    };
    let l = d.hypot();
    if l.is_finite() && l > floor { Some(d / l) } else { tangent(seg, t < 0.5, floor) }
}

/// The shortest portion of an edge with points at `alongs` (in order along it): the stretches between one point and the next and, on an open edge, from the start to
/// the first point and from the last to the end; on a closed edge the last stretch runs from the last point past the start to the first. With no point the one portion is the
/// whole edge.
fn least_portion(length: f64, closed: bool, alongs: &[f64]) -> f64 {
    let (Some(&first), Some(&last)) = (alongs.first(), alongs.last()) else { return length };
    let between = alongs.windows(2).filter_map(|pair| match pair {
        [a, b] => Some(b - a),
        _ => None,
    });
    let ends: [f64; 2] = if closed { [length - last + first, f64::INFINITY] } else { [first, length - last] };
    between.chain(ends).fold(f64::INFINITY, f64::min).max(0.0)
}

/// The smallest gap a doubling would make on an edge with points at `alongs`, in the shape's own units: half of its shortest portion (a doubling puts a new point in the
/// middle of every portion, §3.2).
pub(crate) fn smallest_new_gap(edge: &Edge, alongs: &[f64]) -> f64 {
    least_portion(edge.length, edge.is_closed(), alongs) / 2.0
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/connect/conn_points/edges/edge/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../../kani-tests/crates/engine/src/draw/connect/conn_points/edges/edge/kani_proofs.rs"]
mod kani_proofs;
