//! What an outline is built from: the style, the box of the shape and which way it is turned, and the place of a swimlane's body fill.

use crate::style::{Direction, Style};

/// What an outline is built from: the style, the box of the shape and which way it is turned, and the place of a swimlane's body fill.
pub(in crate::model) struct Ctx<'a> {
    pub(in crate::model) style: &'a Style,
    /// The box in px.
    pub(in crate::model) w: f64,
    pub(in crate::model) h: f64,
    pub(in crate::model) direction: Direction,
    /// Whether a swimlane's body takes the fill (its colour is the header's).
    pub(in crate::model) body_filled: bool,
}

impl Ctx<'_> {
    /// Whether `direction` turns the outline a quarter: the shape is then built in a box of swapped sides.
    pub(in crate::model) fn quarter(&self) -> bool {
        matches!(self.direction, Direction::South | Direction::North)
    }

    /// The box the shape is built in: the box, with its sides swapped for a quarter turn.
    pub(super) fn frame(&self) -> (f64, f64) {
        if self.quarter() { (self.h, self.w) } else { (self.w, self.h) }
    }
}
