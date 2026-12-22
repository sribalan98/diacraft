//! How far from the first of a bundle its connectors have been put: on each side, the last one's place and half the room its label takes.

use super::{Course, P};
use crate::draw::route::STANDOFF;

/// The least space between the labels of two connectors beside each other, in drawing units. The margins of both text blocks fit in it.
const GAP: f64 = 0.2;

/// How far from the first of a bundle its connectors have been put: on each side, the last one's place and half the room its label takes.
#[derive(Default)]
pub(super) struct Lanes {
    count: usize,
    sides: [(f64, f64); 2],
}

impl Lanes {
    /// How far from the first connector of the bundle the next one runs, which takes `course` and has a label of the size `label`.
    pub(super) fn next(&mut self, course: &Course, label: P) -> f64 {
        let half = course.across(label) / 2.0;
        let count = self.count;
        self.count = count.saturating_add(1);
        if count == 0 {
            self.sides = [(0.0, half); 2];
            return 0.0;
        }
        let second = matches!(course, Course::Facing { .. }) && count.is_multiple_of(2);
        let [first_side, second_side] = &mut self.sides;
        let side = if second { second_side } else { first_side };
        let place = side.0 + STANDOFF.max(side.1 + GAP + half);
        *side = (place, half);
        if second { -place } else { place }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/beside/lanes/tests.rs"]
mod tests;
