//! The places where two parts of paths are within [`MERGE`] and run in one direction.

use kurbo::{ParamCurve, PathSeg};

use super::part::Part;
use super::track::{Track, way_of};
use super::{MERGE, NEAREST};
use crate::draw::Problem;
use crate::draw::shapeops::snap::charge;

/// The most the directions of two paths differ (the sine of the angle) where they touch: past it the two part within a few [`MERGE`] and the library tells them apart.
const SLANT: f64 = 0.05;

/// The parameters a part is looked at in, shares of it.
const LOOKS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// How often the stretch between two looks is halved: a double holds no more.
const HALVINGS: u32 = 50;

/// How short a path between two places of it is for the two to be one place of it.
const SAME_PLACE: f64 = 1.0e-3;

/// A place where two paths are within [`MERGE`] of each other, or two parts of one, the earlier first, with places of their [`Track`]s.
#[derive(Clone, Copy, Debug)]
pub(super) struct Contact {
    pub first: usize,
    pub second: usize,
    pub at_first: f64,
    pub at_second: f64,
    /// The sine of the angle between the two: 0 where they touch.
    pub slant: f64,
}

/// One path seen from a place of another: the nearest place, how far to the left of it the other lies, and the sine of the angle the other makes with it.
#[derive(Clone, Copy, Debug)]
struct Look {
    t: f64,
    place: f64,
    off: f64,
    slant: f64,
}

/// `track` seen from the parameter `t` of `seg`, from its place `from` on: `None` past an end of it, where nothing is beside `seg`.
fn look(seg: &PathSeg, t: f64, track: &Track, from: f64, steps: &mut u64) -> Result<Option<Look>, Problem> {
    charge(steps, NEAREST)?;
    let p = seg.eval(t);
    let (place, distance) = track.near(from, p);
    let (Some(way), Some(own)) = (track.way(place), way_of(seg, t)) else { return Ok(None) };
    let aside = p - track.at(place);
    let past = track.tips().is_some_and(|[start, end]| place <= start && aside.dot(way) < -MERGE || place >= end && aside.dot(way) > MERGE);
    let off = if way.cross(aside) < 0.0 { -distance } else { distance };
    Ok((!past && distance.is_finite()).then_some(Look { t, place, off, slant: way.cross(own) }))
}

/// Between two looks whose `value`s have other signs, the one where it is nearest to 0.
fn root(value: fn(&Look) -> f64, ends: (Look, Look), seg: &PathSeg, track: &Track, steps: &mut u64) -> Result<Look, Problem> {
    let (mut low, mut high) = ends;
    for _ in 0..HALVINGS {
        let t = f64::midpoint(low.t, high.t);
        if t <= low.t || t >= high.t || value(&low) == 0.0 || value(&high) == 0.0 {
            break;
        }
        let Some(middle) = look(seg, t, track, low.place, steps)? else { break };
        if value(&middle) == 0.0 || (value(&middle) < 0.0) == (value(&low) < 0.0) { low = middle } else { high = middle }
    }
    Ok(if value(&low).abs() <= value(&high).abs() { low } else { high })
}

/// Whether the two parts can hold a contact at all, told from their boxes, directions and lengths alone.
fn may_meet(p: &Part, q: &Part) -> bool {
    let slack = p.turn + q.turn + SLANT;
    if q.way.cross(p.way).abs() > slack.sin() {
        return false;
    }
    // From a contact to the middle of `p` is half its length at most, in a direction within `slack` of the direction of `q`, which strays from its chord by its turn at most.
    q.way.cross(p.middle - q.middle).abs() <= MERGE + p.length * slack + q.length * q.turn
}

/// Whether two parts of one path are of one segment, or of two that follow each other.
fn neighbours(track: &Track, p: &Part, q: &Part) -> bool {
    let apart = (p.base - q.base).abs();
    p.run == q.run && (apart <= 1.0 || track.closed() && apart >= track.count() - 1.0)
}

/// Adds the contacts of the parts `p` and `q` to `found`: where the two run in one direction, where they cross at a slight angle, and where a part ends close by the other.
pub(super) fn between(tracks: &[Track], p: &Part, q: &Part, found: &mut Vec<Contact>, steps: &mut u64) -> Result<(), Problem> {
    // The one looked from is a curve; two lines that touch lie along each other.
    let (p, q) = if p.curved { (p, q) } else { (q, p) };
    let (Some(own), Some(track)) = (tracks.get(p.run), tracks.get(q.run)) else { return Ok(()) };
    if !p.curved || !may_meet(p, q) || neighbours(own, p, q) || p.seg == q.seg || p.seg == q.seg.reverse() {
        return Ok(());
    }
    let from = q.base + f64::midpoint(q.t0, q.t1);
    let mut places: Vec<f64> = LOOKS.iter().map(|share| p.t0 + (p.t1 - p.t0) * share).collect();
    // Where the other path ends beside this part, the last look before its end is at the end.
    for tip in track.tips().into_iter().flatten() {
        charge(steps, NEAREST)?;
        let (place, distance) = own.near(p.base + f64::midpoint(p.t0, p.t1), track.at(tip));
        if distance <= p.length && place > p.base + p.t0 && place < p.base + p.t1 {
            places.push(place - p.base);
        }
    }
    places.sort_by(f64::total_cmp);
    let mut looks: Vec<Look> = Vec::with_capacity(places.len());
    for t in places {
        looks.extend(look(&p.seg, t, track, from, steps)?);
    }
    let mut best = looks.clone();
    for (x, y) in looks.iter().zip(looks.iter().skip(1)) {
        let reach = (y.t - x.t) / (p.t1 - p.t0) * p.length * x.slant.abs().max(y.slant.abs());
        if x.off.abs().min(y.off.abs()) > MERGE + reach {
            continue;
        }
        if (x.slant < 0.0) != (y.slant < 0.0) {
            best.push(root(|l| l.slant, (*x, *y), &p.seg, track, steps)?);
        }
        if (x.off < 0.0) != (y.off < 0.0) {
            best.push(root(|l| l.off, (*x, *y), &p.seg, track, steps)?);
        }
    }
    for one in best.iter().filter(|l| l.off.abs() <= MERGE && l.slant.abs() <= SLANT) {
        let (mine, other) = ((p.run, p.base + one.t), (q.run, one.place));
        let other = (other.0, if track.closed() { other.1.rem_euclid(track.count()) } else { other.1 });
        let (first, second) = if mine.0 < other.0 || mine.0 == other.0 && mine.1 < other.1 { (mine, other) } else { (other, mine) };
        // Two places of one path a hair apart along it, either way round, are one place of it.
        let one_place = || own.short(first.1, second.1, SAME_PLACE) || own.closed() && own.short(second.1, first.1 + own.count(), SAME_PLACE);
        if p.run == q.run && one_place() {
            continue;
        }
        found.push(Contact { first: first.0, second: second.0, at_first: first.1, at_second: second.1, slant: one.slant });
    }
    Ok(())
}
