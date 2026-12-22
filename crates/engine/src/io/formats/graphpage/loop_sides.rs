//! The sides of its node that the two ends of a loop stand at before the loop is routed.
//!
//! The begin takes the first of the right, top, left and bottom sides, and the end the first of the top, right, bottom and left sides. An end that is at a place already, such as a port, leaves
//! that place free for the other. The engine puts an end glued to the whole of its node on the same sides whenever the node changes, so an importer starts the ends where it will keep them.

use super::node::{Place, SIDES};
use crate::draw::AT_POINT;

/// The rows of [`SIDES`] the begin of a loop takes, in turn: right, top, left, bottom.
const BEGIN: [usize; 4] = [3, 0, 1, 2];

/// The rows of [`SIDES`] the end of a loop takes, in turn: top, right, bottom, left.
const END: [usize; 4] = [0, 3, 2, 1];

/// A side of a node: the row of its connection point, and where that is on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Side {
    pub(crate) row: u32,
    pub(crate) at: P,
}

type P = (f64, f64);

/// Whether two places are not one, as the engine counts it for the ends of a connector.
pub(crate) fn is_apart(a: P, b: P) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) > AT_POINT
}

/// The side the begin of a loop at `place` takes: the first of its sides that is not at `taken`.
pub(crate) fn begin(place: &Place, taken: Option<P>) -> Side {
    first_free(BEGIN, place, taken)
}

/// The side the end of a loop at `place` takes: the first of its sides that is not at `taken`.
pub(crate) fn end(place: &Place, taken: Option<P>) -> Side {
    first_free(END, place, taken)
}

/// The first side of `order` that is not at `taken`, or the first of them when every side is: a node with no size has all four sides at one place.
fn first_free(order: [usize; 4], place: &Place, taken: Option<P>) -> Side {
    let sides: Vec<Side> =
        order.into_iter().filter_map(|row| Some(Side { row: u32::try_from(row).ok()?, at: place.at(SIDES.get(row)?.0) })).collect();
    let free = |side: &&Side| taken.is_none_or(|taken| is_apart(side.at, taken));
    sides.iter().find(free).or(sides.first()).copied().unwrap_or(Side { row: 0, at: place.centre })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/graphpage/loop_sides/tests.rs"]
mod tests;
