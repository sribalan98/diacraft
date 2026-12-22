//! The settings after they are clamped: no number is negative, not finite, or past what a page can hold.

use crate::geom::{Dir, MAX_COORD, clean};
use crate::{Overlap, Separate, Settings};

/// The largest cost: far more than any route's length and far from overflow.
const COST_CAP: f64 = 1.0e12;

/// The settings after they are clamped: no number is negative, not finite, or past what a page can hold.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Clean {
    pub clearance: (f64, f64),
    pub stub: (f64, f64),
    pub spacing: (f64, f64),
    pub bend: f64,
    pub cross: f64,
    pub near: f64,
    pub lean: Option<(Dir, f64)>,
    pub separate: Separate,
    pub overlap: Overlap,
    pub margin: f64,
}

impl Clean {
    pub(crate) fn of(s: &Settings) -> Clean {
        Clean {
            clearance: (clean(s.clearance.0, MAX_COORD), clean(s.clearance.1, MAX_COORD)),
            stub: (clean(s.stub.0, MAX_COORD), clean(s.stub.1, MAX_COORD)),
            spacing: (clean(s.spacing.0, MAX_COORD), clean(s.spacing.1, MAX_COORD)),
            bend: clean(s.bend, COST_CAP),
            cross: clean(s.cross, COST_CAP),
            near: clean(s.near, COST_CAP),
            lean: s.lean.map(|(d, c)| (d, clean(c, COST_CAP))),
            separate: s.separate,
            overlap: s.overlap,
            margin: clean(s.margin, 2.0 * MAX_COORD),
        }
    }
}
