//! From a contact of two paths one way along them, to where they part.

use super::contact::Contact;
use super::track::Track;
use super::{MERGE, NEAREST};
use crate::draw::Problem;
use crate::draw::shapeops::snap::charge;

/// The most steps along the later path: each doubles the distance from the contact, or goes to the next joint.
const FARTHEST: u32 = 400;

/// How often the last step is halved to find where the two part.
const HALVINGS: u32 = 50;

/// The most the rate at which two paths part, where they part, exceeds the mean rate from the contact on: for a gap that grows with the square of the way it is 2, with the
/// fourth power 4. Where two run along each other and then part it is as much as the stretch is longer than a touch.
const STEEPEST: f64 = 8.0;

/// How one side of a zone ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    /// The two part as paths that touch do.
    Parted,
    /// One of them ends, or turns a corner, before that.
    Ended,
    /// They go on along each other.
    Along,
}

/// One side of a zone: the places where it ends on the earlier and on the later path, and how far that is from the contact.
#[derive(Clone, Copy, Debug)]
pub(super) struct Side {
    pub first: f64,
    pub second: f64,
    pub reach: f64,
    pub stop: Stop,
}

/// How far the place `second` of `b` lies to the left of `a`, and the nearest place of `a` to it from `first` on.
fn beside(a: &Track, b: &Track, first: f64, second: f64, steps: &mut u64) -> Result<(f64, f64), Problem> {
    charge(steps, NEAREST)?;
    let p = b.at(second);
    let (place, distance) = a.near(first, p);
    let left = a.way(place).is_some_and(|way| way.cross(p - a.at(place)) >= 0.0);
    Ok((place, if left { distance } else { -distance }))
}

/// Where the paths `a` and `b` part from `contact` on, forward along `b` for `ahead` 1 and back for -1.
pub(super) fn walk(a: &Track, b: &Track, contact: &Contact, ahead: f64, steps: &mut u64) -> Result<Side, Problem> {
    let start = b.at(contact.at_second);
    let (_, off) = beside(a, b, contact.at_first, contact.at_second, steps)?;
    let (mut first, mut second, mut out) = (contact.at_first, contact.at_second, None);
    let side = |first: f64, second: f64, stop| Side { first, second, reach: b.at(second).distance(start), stop };
    for _ in 0..FARTHEST {
        let next = b.along(second, ahead, b.at(second).distance(start).max(MERGE));
        if next == second {
            return Ok(side(first, second, Stop::Ended));
        }
        if b.closed() && (next - contact.at_second).abs() >= b.count() {
            return Ok(side(first, second, Stop::Along));
        }
        let (place, aside) = beside(a, b, first, next, steps)?;
        // Past an end of `a` the later path has gone by it: the zone ends there, if the two are still together.
        if let Some(tip) = a.tips().into_iter().flatten().find(|tip| place == *tip && first != *tip) {
            charge(steps, NEAREST)?;
            let (beyond, distance) = b.near(second, a.at(tip));
            if distance <= MERGE && (beyond - second) * ahead >= 0.0 {
                return Ok(side(tip, beyond, Stop::Ended));
            }
        }
        if aside.abs() > MERGE {
            out = Some(next);
            break;
        }
        (first, second) = (place, next);
    }
    let Some(mut out) = out else { return Ok(side(first, second, Stop::Along)) };
    for _ in 0..HALVINGS {
        let middle = f64::midpoint(second, out);
        if middle == second || middle == out {
            break;
        }
        let (place, aside) = beside(a, b, first, middle, steps)?;
        if aside.abs() > MERGE { out = middle } else { (first, second) = (place, middle) }
    }
    let reach = b.at(second).distance(start);
    let (_, last) = beside(a, b, first, second, steps)?;
    let slant = a.way(first).zip(b.way(second)).map_or(0.0, |(x, y)| x.cross(y).abs());
    let smooth = reach <= 2.0 * MERGE || slant * reach <= STEEPEST * (last - off).abs();
    Ok(side(first, second, if smooth { Stop::Parted } else { Stop::Ended }))
}
