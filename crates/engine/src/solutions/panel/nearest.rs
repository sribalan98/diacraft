//! **The nearest free place**: where a part goes that is put on a space another holds.
//!
//! The candidates are the free places of the same enclosure (one space for a single-pole breaker and a filler, two adjacent spaces of one side for a double-pole breaker); the distance
//! of a place is the straight line from the part's pin, where the person left it, to the pin it would have there, in the drawing's lengths; the nearest wins, and of two as near the one
//! with the lower space number (of a pair, the lower of its two). A grid has at most 24 spaces, so the search is short.

use super::enclosure::{Grid, Place, distance};
use crate::draw::route::P;

/// Two distances within this of each other are one distance (the sums of a grid's shares differ in the last digits).
const AS_NEAR: f64 = 1.0e-6;

/// The free place of `grid` nearest to `pin`, or `None` when no place of that kind is free.
pub(super) fn nearest_free(grid: &Grid, pin: P, double: bool, free: impl Fn(Place) -> bool) -> Option<Place> {
    let mut best: Option<(Place, f64)> = None;
    for place in grid.places(double).filter(|place| free(*place)) {
        let far = distance(pin, grid.centre(place));
        // The places are in the order of their lower numbers, so the first of two as near stays.
        if best.is_none_or(|(_, d)| far < d - AS_NEAR) {
            best = Some((place, far));
        }
    }
    best.map(|(place, _)| place)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/panel/nearest/tests.rs"]
mod tests;
