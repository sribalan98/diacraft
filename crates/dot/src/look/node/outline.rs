//! The outline a node is drawn with: a box, an ellipse or a diamond, and how much bigger it is than what it holds.

use std::f64::consts::SQRT_2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outline {
    Box,
    Ellipse,
    Diamond,
}

impl Outline {
    /// How many times the width and the height of a box the outline has when it goes round the box and through its corners.
    pub(super) fn times_what_it_holds(self) -> f64 {
        match self {
            Outline::Box => 1.0,
            Outline::Ellipse => SQRT_2,
            Outline::Diamond => 2.0,
        }
    }
}
