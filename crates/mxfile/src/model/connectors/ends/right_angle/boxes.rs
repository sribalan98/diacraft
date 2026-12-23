//! The sides of an `orthogonalEdgeStyle` connector with no waypoints (S-R58 point 1; with a `portConstraint`, S-R30).

use super::super::{EAST, NORTH, SOUTH, WEST, Which};
use super::{IN_LINE, Terminal};

/// A left or a right side.
const ACROSS: u8 = EAST | WEST;
/// A top or a bottom.
const DOWN: u8 = NORTH | SOUTH;

/// The side each end is at, as bits of [`port_sides`](super::super::port_sides): the source and the target, given the sides each may use (0 for any).
pub(super) fn sides(source: &Terminal<'_, '_>, target: &Terminal<'_, '_>, allowed: [u8; 2]) -> [u8; 2] {
    let (a, b) = (source.round_box(), target.round_box());
    let gap_across = b.x - a.right() > IN_LINE || a.x - b.right() > IN_LINE;
    let gap_down = b.y - a.bottom() > IN_LINE || a.y - b.bottom() > IN_LINE;
    let [from, to] = allowed.map(|sides| if sides == 0 { ACROSS | DOWN } else { sides });
    let wanted = match (gap_across, gap_down) {
        (true, true) if from & ACROSS != 0 && to & DOWN != 0 => [ACROSS, DOWN],
        (true, true) if from & DOWN != 0 && to & ACROSS != 0 => [DOWN, ACROSS],
        (true, false) => [ACROSS, ACROSS],
        _ => [DOWN, DOWN],
    };
    let [want_from, want_to] = wanted;
    let (near, far) = (source.centre(), target.centre());
    [taken(Which::Source, from, want_from, (far.x - near.x, far.y - near.y)), taken(Which::Target, to, want_to, (near.x - far.x, near.y - far.y))]
}

/// The one side of `wanted` (a left or right side, or a top or bottom) that an end may use, else one of the other two, chosen toward `along` (the other end from this one).
fn taken(which: Which, may: u8, wanted: u8, along: (f64, f64)) -> u8 {
    let pair = if may & wanted != 0 { wanted } else { (ACROSS | DOWN) ^ wanted };
    let (low, high, delta) = if pair == ACROSS { (WEST, EAST, along.0) } else { (NORTH, SOUTH, along.1) };
    match may & pair {
        both if both == pair => {
            if delta < -IN_LINE || (delta <= IN_LINE && which == Which::Source) {
                low
            } else {
                high
            }
        }
        one => one,
    }
}
