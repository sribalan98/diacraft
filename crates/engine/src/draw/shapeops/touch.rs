//! Touches: the places where two paths, or two parts of one, run along the same line within [`MERGE`] and do not cross for good (SHAPEOPS-TRIM-TOUCH).
//!
//! Beside such a place the paths part by less than a sweep can tell: a line on a circle of radius 1 is 1E-7 from it over a stretch 9E-4 long. The path library puts
//! none, one or two junctions there, as the rounding falls, so a path was cut there or not, and a stray piece was left between two junctions. The place is found here
//! from the curves themselves, before the library is asked, and is one place whatever the side and the size:
//!
//! 1. [`contact`] finds where the two are nearest with one direction, between the short [`part`]s of the segments whose boxes meet;
//! 2. [`side`] goes from there both ways, to where the two are [`MERGE`] apart: the *zone* of the touch. Two paths that run along each other farther than a touch does
//!    are no touch, and the library keeps the stretch they share once;
//! 3. [`weave`] gives the library the later path without its zone, and puts the zone back afterwards, both paths cut in the one place.
//!
//! Before all that a curve drawn again in one place is left out ([`again`]). A region whose outline touches itself in such a place is taken apart there ([`pinch`]).

mod again;
mod contact;
mod part;
mod pinch;
mod side;
mod track;
mod weave;

use std::collections::HashMap;

use kurbo::{BezPath, Rect};

pub(super) use self::again::distinct;
use self::contact::Contact;
use self::part::Part;
use self::side::{Side, Stop};
pub(super) use self::track::Track;
pub(super) use self::weave::cut;
use super::snap::Grid;
use super::{MAX_PRODUCED, MERGE, snap};
use crate::draw::Problem;

/// The most steps the search for touches takes, a nearest-point search counted as [`NEAREST`] of them.
const STEPS: u64 = 60_000_000;

/// The steps one nearest-point search is charged.
const NEAREST: u64 = 16;

/// The most parts of which every pair is looked at: a face of a Fragment has a few, and there are thousands of faces.
const FEW: usize = 64;

/// How far from the origin of the working frame a path that touches another may go.
const FARTHEST: f64 = 1.0e8;

/// How much farther one side of a zone may go to the end of a path, or to a corner, than the other goes to where the two part.
const LOPSIDED: f64 = 2.0;

/// The stretch of one path within a touch, in places of its [`Track`]: `from <= at <= to`. On a closed path `from` may lie before the start and `to` past the end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Zone {
    pub run: usize,
    pub from: f64,
    /// Where the path is nearest to the other with the other's direction: the place of the touch.
    pub at: f64,
    pub to: f64,
}

/// One touch: the zone on the earlier path and the zone on the later one, or on the earlier and the later part of one path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Touch {
    pub first: Zone,
    pub second: Zone,
}

/// The contacts of every two parts whose boxes meet and of which one is a curve: all of a few are gone through, and more go by a grid.
fn contacts(tracks: &[Track], parts: &[Part], steps: &mut u64) -> Result<Vec<Contact>, Problem> {
    let rects: Vec<Rect> = parts.iter().map(|p| p.rect).collect();
    let grid = if rects.len() > FEW { Some(Grid::build(&rects, steps)?) } else { None };
    let mut found: Vec<Contact> = Vec::new();
    for (m, part) in parts.iter().enumerate().filter(|(_, p)| p.curved) {
        // Two curves meet once, seen from the earlier.
        let mut look = |n: usize, steps: &mut u64| match parts.get(n) {
            Some(other) if !other.curved || n > m => contact::between(tracks, part, other, &mut found, steps),
            _ => Ok(()),
        };
        if let Some(grid) = &grid {
            grid.meeting(&rects, m, steps, look)?;
            continue;
        }
        snap::charge(steps, rects.len() as u64)?;
        for (n, _) in rects.iter().enumerate().filter(|(_, rect)| rect.overlaps(part.rect)) {
            look(n, steps)?;
        }
    }
    Ok(found)
}

/// Whether the two places of `contact` lie in the zones of `touch`, counted round on a closed path.
fn holds(tracks: &[Track], touch: &Touch, contact: &Contact) -> bool {
    let on = |zone: &Zone, place: f64| tracks.get(zone.run).is_some_and(|track| track.within(place, zone.from, zone.to).is_some());
    on(&touch.first, contact.at_first) && on(&touch.second, contact.at_second)
}

/// The zone about `contact`, and whether the two part at both ends of it as paths that touch do. A zone that is no touch is a stretch the two run along each other.
fn zone(tracks: &[Track], contact: &Contact, steps: &mut u64) -> Result<Option<(Touch, bool)>, Problem> {
    let (Some(a), Some(b)) = (tracks.get(contact.first), tracks.get(contact.second)) else { return Ok(None) };
    let back = side::walk(a, b, contact, -1.0, steps)?;
    let on = side::walk(a, b, contact, 1.0, steps)?;
    let touch = Touch {
        first: Zone { run: contact.first, from: back.first.min(on.first), at: contact.at_first, to: back.first.max(on.first) },
        second: Zone { run: contact.second, from: back.second, at: contact.at_second, to: on.second },
    };
    let short = |one: &Side, other: &Side| other.stop == Stop::Parted && one.reach <= LOPSIDED * other.reach.max(MERGE);
    let parts = match (back.stop, on.stop) {
        (Stop::Along, _) | (_, Stop::Along) => false,
        (Stop::Parted, Stop::Parted) => true,
        _ => short(&back, &on) || short(&on, &back),
    };
    // Two parts of one path that lie next to each other along it are the path, and touch nothing.
    let apart = contact.first != contact.second || touch.first.to < touch.second.from && !a.within_lap(&touch.first, &touch.second);
    Ok(Some((touch, parts && apart)))
}

/// Every touch of the paths, by the later path, then the earlier. Paths of straight lines only have none. Refused in words past [`STEPS`].
pub(super) fn find(tracks: &[Track]) -> Result<Vec<Touch>, Problem> {
    // The steps are all that can fail.
    search(tracks, &mut { STEPS }).map_err(|_| too_many())
}

/// The faces of a Fragment, each that only holds together in places where its outline touches itself as the faces it is.
pub(super) fn parted(faces: Vec<BezPath>) -> Result<Vec<BezPath>, Problem> {
    // More faces than a command makes shapes of are refused whatever they are.
    if faces.len() > MAX_PRODUCED {
        return Ok(faces);
    }
    let mut steps = STEPS;
    let mut out = Vec::with_capacity(faces.len());
    for face in faces {
        match pinch::parted(&face, &mut steps).map_err(|_| too_many())? {
            Some(faces) => out.extend(faces),
            None => out.push(face),
        }
    }
    Ok(out)
}

/// `path`, the outlines of any number of regions, with each region that only holds together where its outline touches itself as the regions it is there cut into: the library
/// may give two that only touch as one. Each is looked at alone, for the tips of two regions meet in one place and are not to be joined there. The path as it is where no
/// region is so, and where that is too much to look for: it draws the same.
pub(super) fn apart(path: BezPath) -> BezPath {
    let Ok(regions) = pinch::regions(&path, &mut { STEPS }) else { return path };
    let had = regions.len();
    match parted(regions) {
        Ok(made) if made.len() > had => made.into_iter().flatten().collect(),
        _ => path,
    }
}

fn too_many() -> Problem {
    Problem::failed(format!(
        "finding where the paths touch would take more than {STEPS} steps: too many curves lie close to others, and the command is refused"
    ))
}

fn search(tracks: &[Track], steps: &mut u64) -> Result<Vec<Touch>, Problem> {
    // So far out a double is coarser than the tolerance, and nothing can be said to touch.
    if tracks.iter().any(|track| track.goes_past(FARTHEST)) {
        return Ok(Vec::new());
    }
    let parts: Vec<Part> = tracks.iter().enumerate().flat_map(|(run, track)| part::parts_of(run, track)).collect();
    if !parts.iter().any(|p| p.curved) {
        return Ok(Vec::new());
    }
    let mut contacts = contacts(tracks, &parts, steps)?;
    // The contacts of two paths stand together, the truest first: the others in its zone are the same touch, or the same stretch the two run along.
    contacts.sort_by(|x, y| {
        (x.second, x.first)
            .cmp(&(y.second, y.first))
            .then(x.slant.abs().total_cmp(&y.slant.abs()))
            .then(x.at_second.total_cmp(&y.at_second))
            .then(x.at_first.total_cmp(&y.at_first))
    });
    let mut touches: Vec<Touch> = Vec::new();
    for same in contacts.chunk_by(|x, y| (x.first, x.second) == (y.first, y.second)) {
        // The zones looked at, touches or not, by the segments of the later path they lie on.
        let mut seen: HashMap<u64, Vec<Touch>> = HashMap::new();
        for contact in same {
            let near = seen.get(&(contact.at_second.floor() + 0.0).to_bits()).map_or(&[][..], Vec::as_slice);
            snap::charge(steps, 1 + near.len() as u64)?;
            if near.iter().any(|touch| holds(tracks, touch, contact)) {
                continue;
            }
            let Some((touch, parts)) = zone(tracks, contact, steps)? else { continue };
            for base in tracks.get(contact.second).into_iter().flat_map(|track| track.bases(&touch.second)) {
                seen.entry(base.to_bits()).or_default().push(touch);
            }
            if parts {
                touches.push(touch);
            }
        }
    }
    Ok(touches)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/touch/tests.rs"]
mod tests;
