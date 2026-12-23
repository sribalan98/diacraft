//! Faces that only touch: a face whose outline passes one place twice, its inside narrowed to nothing between the two passes, is as many faces as it is there cut into.
//!
//! The path library joins two such faces into one outline where it finds no place for the touch between them ([`super`] says why): the two corners a circle in a square
//! leaves on a side came as one shape. The outline is taken apart at each such place, each arrival going on along the other pass, and the rings made are laid together again as
//! outer boundaries with their holes.

use kurbo::{BezPath, Point, Shape as _};

use super::track::Track;
use super::{Touch, search};
use crate::draw::Problem;
use crate::draw::shapeops::runs::{Run, Seg, runs_of};
use crate::draw::shapeops::snap::charge;
use crate::draw::shapeops::{MERGE, MIN_AREA};

/// One pass of an outline through a place where it is pinched: the ring and the place on it, and the number of the other pass.
#[derive(Clone, Copy, Debug)]
struct Pass {
    ring: usize,
    place: f64,
    other: usize,
}

/// Whether the inside of the face, which lies on the left of its rings, narrows to nothing between the two passes of `touch`: they run opposite ways, each with the other on
/// its left. The side is told at the ends of the zone, where the two are apart: at the touch itself the one lies on the other or a hair past it, as the rounding falls.
/// Two that part as paths that touch do are [`MERGE`] apart at one end at least. Two tips that meet go on in one line, are nothing apart at both, and are no such place.
fn pinched(rings: &[Track], touch: &Touch) -> bool {
    let (Some(a), Some(b)) = (rings.get(touch.first.run), rings.get(touch.second.run)) else { return false };
    let Some((way, back)) = a.way(touch.first.at).zip(b.way(touch.second.at)) else { return false };
    let left = |mine: f64, other: f64| way.cross(b.at(other) - a.at(mine));
    // Of two that run opposite ways the one zone starts beside the end of the other.
    way.dot(back) < 0.0 && left(touch.first.to, touch.second.from) + left(touch.first.from, touch.second.to) > MERGE / 2.0
}

/// `to` added to the end of `ring`, which ends a hair from where it starts: the end is moved onto the start.
fn append(ring: &mut Run, to: Run) {
    meet(ring, to.start);
    ring.segs.extend(to.segs);
}

/// Moves the end of the ring onto `p`.
fn meet(ring: &mut Run, p: Point) {
    if let Some(Seg::Line(end) | Seg::Cubic(_, _, end) | Seg::Arc { to: end, .. }) = ring.segs.last_mut() {
        *end = p;
    }
}

/// The rings gone round with every pass left along its other: `None` when a pass is missing its other, which none is.
fn relinked(rings: &[Track], passes: &[Pass]) -> Option<Vec<Run>> {
    // From each pass on, the ring goes to the next pass on it, counted round: its own place again when it is the only one.
    let next = |from: usize| -> Option<(usize, f64)> {
        let one = passes.get(from)?;
        let count = rings.get(one.ring)?.count();
        let ahead = |to: &Pass| if to.place > one.place { to.place } else { to.place + count };
        passes.iter().enumerate().filter(|(_, p)| p.ring == one.ring).map(|(i, p)| (i, ahead(p))).min_by(|x, y| x.1.total_cmp(&y.1))
    };
    let mut gone = vec![false; passes.len()];
    let mut made: Vec<Run> = Vec::new();
    for start in 0..passes.len() {
        let (mut at, mut ring): (usize, Option<Run>) = (start, None);
        while !*gone.get(at)? {
            *gone.get_mut(at)? = true;
            let pass = passes.get(at)?;
            let (reached, to) = next(at)?;
            let piece = rings.get(pass.ring)?.stretch(pass.place, to);
            match ring.as_mut() {
                Some(ring) => append(ring, piece),
                None => ring = Some(piece),
            }
            at = passes.get(reached)?.other;
        }
        if let Some(mut ring) = ring {
            let start = ring.start;
            meet(&mut ring, start);
            made.push(ring);
        }
    }
    let whole = rings.iter().enumerate().filter(|(i, _)| !passes.iter().any(|p| p.ring == *i));
    made.extend(whole.map(|(_, ring)| ring.stretch(0.0, ring.count())));
    Some(made)
}

fn closed(ring: &Run) -> BezPath {
    let mut path = ring.path();
    path.close_path();
    path
}

/// The rings of `path`, turned so that an outer boundary runs anticlockwise and a hole clockwise. The library gives them so, or all of them the other way: the largest ring is
/// an outer one.
fn rings_of(path: &BezPath) -> Vec<Run> {
    let rings = runs_of(path);
    let largest = rings.iter().map(|ring| closed(ring).area()).fold(0.0_f64, |best, area| if area.abs() > best.abs() { area } else { best });
    if largest < 0.0 { rings.iter().map(Run::reversed).collect() } else { rings }
}

/// The rings laid together: each outer boundary with the holes in it. A hole is in the smallest boundary round it, told from the middle of its first segment, which is on no
/// other ring.
fn laid(rings: Vec<BezPath>, steps: &mut u64) -> Result<Vec<BezPath>, Problem> {
    let (outer, holes): (Vec<BezPath>, Vec<BezPath>) = rings.into_iter().partition(|ring| ring.area() > 0.0);
    let segments: u64 = outer.iter().map(|ring| ring.elements().len() as u64).sum();
    charge(steps, segments.saturating_mul(holes.len() as u64))?;
    let mut faces = outer.clone();
    for hole in holes {
        let Some(inside) = hole.segments().next().map(|seg| kurbo::ParamCurve::eval(&seg, 0.5)) else { continue };
        let round = outer.iter().enumerate().filter(|(_, path)| path.winding(inside) != 0).min_by(|a, b| a.1.area().total_cmp(&b.1.area()));
        if let Some(face) = round.and_then(|(i, _)| faces.get_mut(i)) {
            face.extend(hole);
        }
    }
    Ok(faces)
}

/// The regions the outlines of `path` bound, each an outer boundary with its holes.
pub(super) fn regions(path: &BezPath, steps: &mut u64) -> Result<Vec<BezPath>, Problem> {
    laid(rings_of(path).iter().map(closed).collect(), steps)
}

/// The faces `face` is, cut where it is only pinched together: `None` when it is one.
pub(in crate::draw::shapeops) fn parted(face: &BezPath, steps: &mut u64) -> Result<Option<Vec<BezPath>>, Problem> {
    let tracks: Vec<Track> = rings_of(face).iter().map(Track::of).collect();
    let mut passes: Vec<Pass> = Vec::new();
    for touch in search(&tracks, steps)?.iter().filter(|touch| pinched(&tracks, touch)) {
        let n = passes.len();
        passes.push(Pass { ring: touch.first.run, place: touch.first.at, other: n + 1 });
        passes.push(Pass { ring: touch.second.run, place: touch.second.at, other: n });
    }
    if passes.is_empty() {
        return Ok(None);
    }
    charge(steps, (passes.len() as u64).saturating_pow(2))?;
    let rings: Vec<BezPath> =
        relinked(&tracks, &passes).unwrap_or_default().iter().map(closed).filter(|path| path.area().abs() >= MIN_AREA).collect();
    if rings.iter().filter(|ring| ring.area() > 0.0).count() < 2 {
        return Ok(None);
    }
    laid(rings, steps).map(Some)
}
