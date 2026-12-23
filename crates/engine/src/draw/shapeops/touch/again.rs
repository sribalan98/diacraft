//! Curves drawn again: of several that lie on each other from end to end, the first is the path.
//!
//! Where two equal curves lie on each other the path library cuts both in places nothing meets them. Two that look equal need not be drawn through the same points: a circle is as many cubics as
//! its size asks for, from where it starts, and one turned round starts elsewhere. So the curves are compared as they run, and not point by point.

use std::collections::HashMap;

use kurbo::Point;

use super::track::Track;
use super::{MERGE, NEAREST, STEPS, too_many};
use crate::draw::Problem;
use crate::draw::shapeops::cell_of;
use crate::draw::shapeops::runs::{Run, Seg};
use crate::draw::shapeops::snap::charge;
use crate::draw::shapeops::trim::{Ends, ends_about};

/// The `runs` without each curve that is an earlier one drawn again, in either direction. The library does keep one of equal paths of straight lines, and those are left to it.
pub(in crate::draw::shapeops) fn distinct(runs: &[Run]) -> Result<Vec<Run>, Problem> {
    kept(runs, &mut { STEPS }).map_err(|_| too_many())
}

fn kept(runs: &[Run], steps: &mut u64) -> Result<Vec<Run>, Problem> {
    // The curves kept, by the lower left corner of their box, and the upper right corner of each.
    let mut corners = Ends::new();
    let mut far: HashMap<usize, Point> = HashMap::new();
    let mut kept: Vec<Run> = Vec::new();
    for run in runs {
        if run.segs.iter().all(|seg| matches!(seg, Seg::Line(_))) {
            kept.push(run.clone());
            continue;
        }
        let bounds = run.bounds();
        let (low, high) = (Point::new(bounds.x0, bounds.y0), Point::new(bounds.x1, bounds.y1));
        let mut again = false;
        for entries in ends_about(&corners, low) {
            charge(steps, entries.len() as u64)?;
            for (k, _) in entries.iter().filter(|(_, at)| at.distance(low) <= MERGE) {
                let Some((one, other)) = kept.get(*k).zip(far.get(k)) else { continue };
                again = again || other.distance(high) <= MERGE && draws_again(one, run, steps)?;
            }
        }
        if !again {
            corners.entry(cell_of(low)).or_default().push((kept.len(), low));
            far.insert(kept.len(), high);
            kept.push(run.clone());
        }
    }
    Ok(kept)
}

/// Whether `again` is the path `one` drawn again: each goes over the whole of the other within [`MERGE`], both in one direction or one against the other.
fn draws_again(one: &Run, again: &Run, steps: &mut u64) -> Result<bool, Problem> {
    for one in [one.clone(), one.reversed()] {
        if goes_over(&one, again, steps)? && goes_over(again, &one, steps)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether `again` runs along the whole of `one` once, from where `again` starts, which on a closed path is any place of it.
fn goes_over(one: &Run, again: &Run, steps: &mut u64) -> Result<bool, Problem> {
    let track = Track::of(one);
    if track.closed() != again.closed() {
        return Ok(false);
    }
    charge(steps, NEAREST * one.segs.len() as u64)?;
    // A path that crosses itself passes its start more than once.
    for (base, _) in track.segments() {
        let (from, distance) = track.near(base + 0.5, again.start);
        if distance > MERGE || !track.closed() && one.start.distance(again.start) > MERGE {
            continue;
        }
        charge(steps, 2 * NEAREST * again.segs.len() as u64)?;
        let Some((to, _)) = track.follow(from, again, MERGE) else { continue };
        let whole = if track.closed() { (to - from - track.count()).abs() < 0.5 } else { one.end().distance(again.end()) <= MERGE };
        if whole {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/shapeops/touch/again/tests.rs"]
mod tests;
