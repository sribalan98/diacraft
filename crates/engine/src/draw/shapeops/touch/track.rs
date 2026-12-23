//! A path with its places numbered: place `k + t` is the parameter `t` of the segment `k`.

use kurbo::{Line, ParamCurve, ParamCurveNearest, PathSeg, Point, Vec2};

use super::Zone;
use crate::draw::shapeops::runs::{Run, Seg};

/// How near an end of a segment, in its parameter, is that end.
const AT_END: f64 = 1.0e-9;

/// How short a part of a segment, in its parameter, is none.
const NOTHING: f64 = 1.0e-12;

/// The most segments a nearest-point search goes along the path.
const FARTHEST: usize = 64;

/// A path as segments, its last point put on its start when it is closed. The places of a closed path go round: `place` and `place + count` are one.
#[derive(Clone, Debug)]
pub(in crate::draw::shapeops) struct Track {
    segs: Vec<PathSeg>,
    count: f64,
    closed: bool,
}

impl Track {
    pub(in crate::draw::shapeops) fn of(run: &Run) -> Track {
        let mut segs: Vec<PathSeg> = run.path().segments().collect();
        let closed = run.closed();
        if closed {
            match segs.last_mut() {
                Some(PathSeg::Line(l)) => l.p1 = run.start,
                Some(PathSeg::Quad(q)) => q.p2 = run.start,
                Some(PathSeg::Cubic(c)) => c.p3 = run.start,
                None => {}
            }
        }
        let count = f64::from(u32::try_from(segs.len()).unwrap_or(u32::MAX));
        Track { segs, count, closed }
    }

    /// Whether a point the path is drawn through or pulled by lies farther than `most` from the origin in x or in y, or is no number.
    pub(super) fn goes_past(&self, most: f64) -> bool {
        let far = |p: Point| !(p.x.abs() <= most && p.y.abs() <= most);
        self.segs.iter().any(|seg| match *seg {
            PathSeg::Line(l) => far(l.p0) || far(l.p1),
            PathSeg::Quad(q) => far(q.p0) || far(q.p1) || far(q.p2),
            PathSeg::Cubic(c) => far(c.p0) || far(c.p1) || far(c.p2) || far(c.p3),
        })
    }

    /// How many segments the path has: the place of its end.
    pub(super) fn count(&self) -> f64 {
        self.count
    }

    pub(super) fn closed(&self) -> bool {
        self.closed
    }

    /// The segments, each with the place it starts at.
    pub(super) fn segments(&self) -> impl Iterator<Item = (f64, &PathSeg)> {
        self.segs.iter().zip(0_u32..).map(|(seg, k)| (f64::from(k), seg))
    }

    /// The segment that starts at the whole place `base`, counted round on a closed path.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number from 0 to the count of the segments, which a vector holds"
    )]
    fn seg(&self, base: f64) -> Option<&PathSeg> {
        let base = if self.closed { base.rem_euclid(self.count) } else { base };
        if (0.0..self.count).contains(&base) { self.segs.get(base as usize) } else { None }
    }

    /// The whole place the segment of `place` starts at: the last one's for the end of an open path.
    fn base(&self, place: f64) -> f64 {
        if self.closed { place.floor() } else { place.floor().clamp(0.0, (self.count - 1.0).max(0.0)) }
    }

    pub(super) fn at(&self, place: f64) -> Point {
        let base = self.base(place);
        self.seg(base).map_or(Point::ZERO, |seg| seg.eval((place - base).clamp(0.0, 1.0)))
    }

    /// The direction of the path at `place`.
    pub(super) fn way(&self, place: f64) -> Option<Vec2> {
        let base = self.base(place);
        self.seg(base).and_then(|seg| way_of(seg, (place - base).clamp(0.0, 1.0)))
    }

    /// The two ends of an open path.
    pub(super) fn tips(&self) -> Option<[f64; 2]> {
        (!self.closed && self.count > 0.0).then_some([0.0, self.count])
    }

    /// `place` counted round to lie from `from` to `to`, if it does within a hair.
    pub(super) fn within(&self, place: f64, from: f64, to: f64) -> Option<f64> {
        let place = if self.closed { from - AT_END + (place - from + AT_END).rem_euclid(self.count) } else { place };
        (place >= from - AT_END && place <= to + AT_END).then_some(place)
    }

    /// The whole places of the segments `zone` lies on, and the ones its ends are a hair from, counted round.
    pub(super) fn bases(&self, zone: &Zone) -> Vec<f64> {
        let (mut base, last) = ((zone.from - AT_END).floor(), (zone.to + AT_END).floor());
        let mut bases = Vec::new();
        while base <= last {
            // The sum makes a negative nothing the plain one.
            bases.push(if self.closed { base.rem_euclid(self.count) + 0.0 } else { base + 0.0 });
            base += 1.0;
        }
        bases
    }

    /// Whether two zones of this closed path meet round its start.
    pub(super) fn within_lap(&self, first: &Zone, second: &Zone) -> bool {
        self.closed && second.to >= first.from + self.count
    }

    /// The nearest place to `p` on the segment at the whole place `base`, and how far it is.
    fn nearest_on(&self, base: f64, p: Point) -> Option<(f64, f64)> {
        let nearest = self.seg(base)?.nearest(p, 1.0e-13);
        Some((nearest.t, nearest.distance_sq.sqrt()))
    }

    /// The nearest place to `p` along the path from `from`: on that segment, and on the ones after it (or before it) as long as they come nearer. → the place, and how far it is.
    pub(super) fn near(&self, from: f64, p: Point) -> (f64, f64) {
        let mut base = self.base(from);
        let Some((mut t, mut distance)) = self.nearest_on(base, p) else { return (from, f64::INFINITY) };
        for _ in 0..FARTHEST {
            let step = if t >= 1.0 - AT_END {
                1.0
            } else if t <= AT_END {
                -1.0
            } else {
                break;
            };
            match self.nearest_on(base + step, p) {
                Some((next, nearer)) if nearer < distance => (base, t, distance) = (base + step, next, nearer),
                _ => break,
            }
        }
        (base + t, distance)
    }

    /// The place about `length` from `place` along the path, forward for `ahead` 1 and back for -1: at most a quarter of a segment on, and never past the next joint.
    pub(super) fn along(&self, place: f64, ahead: f64, length: f64) -> f64 {
        // Going back from a joint, the segment gone along is the one before it.
        let base = if ahead < 0.0 && place.fract() == 0.0 { place - 1.0 } else { self.base(place) };
        let Some(seg) = self.seg(base) else { return place };
        let t = (place - base).clamp(0.0, 1.0);
        let near = (t + ahead * 1.0e-3).clamp(0.0, 1.0);
        let speed = seg.eval(near).distance(seg.eval(t)) / (near - t).abs();
        let step = if speed > 0.0 { (length / speed).min(0.25) } else { 0.25 };
        base + (t + ahead * step).clamp(0.0, 1.0)
    }

    /// Whether the path from `from` on to `to` is `most` long at most, each segment measured by the chords of its halves.
    pub(super) fn short(&self, from: f64, to: f64, most: f64) -> bool {
        let (mut place, mut length) = (from, 0.0);
        while place < to && length <= most {
            let next = (place.floor() + 1.0).min(to);
            let middle = self.at(f64::midpoint(place, next));
            length += self.at(place).distance(middle) + middle.distance(self.at(next));
            place = next;
        }
        length <= most
    }

    /// The path from `from` to `to`, each segment the part of it that lies between.
    pub(super) fn stretch(&self, from: f64, to: f64) -> Run {
        let mut run = Run { start: self.at(from), segs: Vec::new() };
        let mut base = self.base(from);
        while base < to {
            let (t0, t1) = ((from - base).max(0.0), (to - base).min(1.0));
            if let Some(seg) = self.seg(base).filter(|_| t1 - t0 > NOTHING) {
                let sub = if t0 > 0.0 || t1 < 1.0 { seg.subsegment(t0..t1) } else { *seg };
                run.segs.push(match sub {
                    PathSeg::Line(l) => Seg::Line(l.p1),
                    PathSeg::Cubic(c) => Seg::Cubic(c.p1, c.p2, c.p3),
                    PathSeg::Quad(q) => {
                        let c = q.raise();
                        Seg::Cubic(c.p1, c.p2, c.p3)
                    }
                });
            }
            base += 1.0;
        }
        run
    }

    /// The path a piece of it follows from `from`: where the piece ends, and the farthest it strays from this path. `None` when that is more than `most`, and it is no stretch
    /// of this path.
    pub(super) fn follow(&self, from: f64, piece: &Run, most: f64) -> Option<(f64, f64)> {
        let (mut place, mut pen, mut strays) = (from, piece.start, 0.0_f64);
        for seg in &piece.segs {
            let seg = match *seg {
                Seg::Line(p) => PathSeg::Line(Line::new(pen, p)),
                Seg::Cubic(a, b, p) => PathSeg::Cubic(kurbo::CubicBez::new(pen, a, b, p)),
                Seg::Arc { .. } => return None,
            };
            let (middle, off_middle) = self.near(place, seg.eval(0.5));
            let (end, off_end) = self.near(middle, seg.eval(1.0));
            if middle < place - AT_END || end <= middle {
                return None;
            }
            strays = strays.max(off_middle).max(off_end);
            if strays > most {
                return None;
            }
            (place, pen) = (end, seg.eval(1.0));
        }
        Some((place, strays))
    }
}

/// The direction `seg` runs in at `t`, of length 1: a segment that stands still there gives the direction beside it, and one of no length none.
pub(super) fn way_of(seg: &PathSeg, t: f64) -> Option<Vec2> {
    let along = match seg {
        PathSeg::Line(l) => l.p1 - l.p0,
        PathSeg::Quad(q) => (q.p1 - q.p0) * (1.0 - t) + (q.p2 - q.p1) * t,
        PathSeg::Cubic(c) => {
            let s = 1.0 - t;
            (c.p1 - c.p0) * (s * s) + (c.p2 - c.p1) * (2.0 * s * t) + (c.p3 - c.p2) * (t * t)
        }
    };
    let beside = || seg.eval((t + 1.0e-4).min(1.0)) - seg.eval((t - 1.0e-4).max(0.0));
    [along].into_iter().chain(std::iter::once_with(beside)).find(|v| v.hypot() > 1.0e-12).map(|v| v / v.hypot())
}
