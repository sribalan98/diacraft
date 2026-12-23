//! The short parts a path is looked at in: a straight segment whole, and a curve in parts that turn little.

use kurbo::{ParamCurve, PathSeg, Point, Rect, Vec2};

use super::track::{Track, way_of};
use crate::draw::shapeops::MERGE;

/// The most a part of a curve turns, in radians, by its control polygon.
const TURN: f64 = 0.2;

/// A curve that turns less than this whole is as straight as a line.
const STRAIGHT: f64 = 1.0e-7;

/// How often a curve is halved at most.
const DEPTH: u32 = 6;

/// A part of one segment of a path.
#[derive(Clone, Copy, Debug)]
pub(super) struct Part {
    /// The path, and the whole place the segment starts at.
    pub run: usize,
    pub base: f64,
    /// The segment, and the part of it: from `t0` to `t1`.
    pub seg: PathSeg,
    pub t0: f64,
    pub t1: f64,
    /// The box that holds it, grown by [`MERGE`].
    pub rect: Rect,
    /// Its middle, its direction from end to end, its length at most and how far it turns.
    pub middle: Point,
    pub way: Vec2,
    pub length: f64,
    pub turn: f64,
    pub curved: bool,
}

/// The points a segment is pulled by, ends included.
fn points(seg: &PathSeg) -> Vec<Point> {
    match *seg {
        PathSeg::Line(l) => vec![l.p0, l.p1],
        PathSeg::Quad(q) => vec![q.p0, q.p1, q.p2],
        PathSeg::Cubic(c) => vec![c.p0, c.p1, c.p2, c.p3],
    }
}

/// How far the control polygon turns altogether, and how long it is.
fn turn_and_length(points: &[Point]) -> (f64, f64) {
    let legs: Vec<Vec2> = points.iter().zip(points.iter().skip(1)).map(|(a, b)| *b - *a).filter(|leg| leg.hypot() > 0.0).collect();
    let turn = legs.iter().zip(legs.iter().skip(1)).map(|(a, b)| a.cross(*b).atan2(a.dot(*b)).abs()).sum();
    (turn, legs.iter().map(|leg| leg.hypot()).sum())
}

/// The parts of the path `run`: a straight segment is one, a curve is halved until each part turns [`TURN`] at most. A part that still turns more at the last halving
/// (a cusp) is left out, as is a segment of no length: the library has what happens there.
pub(super) fn parts_of(run: usize, track: &Track) -> Vec<Part> {
    let mut parts = Vec::new();
    for (base, seg) in track.segments() {
        let curved = !matches!(seg, PathSeg::Line(_)) && turn_and_length(&points(seg)).0 > STRAIGHT;
        let mut open = vec![(0.0, 1.0, 0)];
        while let Some((t0, t1, depth)) = open.pop() {
            let sub = seg.subsegment(t0..t1);
            let pulled = points(&sub);
            let (turn, length) = turn_and_length(&pulled);
            if curved && turn > TURN && depth < DEPTH {
                let half = f64::midpoint(t0, t1);
                open.extend([(half, t1, depth + 1), (t0, half, depth + 1)]);
                continue;
            }
            let chord = sub.end() - sub.start();
            let way = if chord.hypot() > 0.0 { Some(chord / chord.hypot()) } else { way_of(&sub, 0.5) };
            let (Some(way), Some(first)) = (way.filter(|_| length > 0.0 && turn <= 2.0 * TURN), pulled.first()) else { continue };
            let rect = pulled.iter().fold(Rect::from_points(*first, *first), |rect, p| rect.union_pt(*p)).inflate(MERGE, MERGE);
            parts.push(Part { run, base, seg: *seg, t0, t1, rect, middle: sub.eval(0.5), way, length, turn, curved });
        }
    }
    parts
}
