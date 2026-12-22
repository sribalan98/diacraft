//! The linear map of a turn and flips: the flips first, then the turn counterclockwise.

use crate::write::elements::own::PageTurn;

/// The linear map of a turn and flips: the flips first, then the turn counterclockwise.
pub(super) struct Axes {
    pub(super) turn: PageTurn,
    pub(super) sin: f64,
    cos: f64,
}

impl Axes {
    pub(super) fn of(turn: PageTurn) -> Axes {
        let (sin, cos) = turn.angle.sin_cos();
        Axes { turn, sin, cos }
    }

    /// A point of the group's axes on the page: `R(a) F p`.
    pub(super) fn on_page(&self, (u, v): (f64, f64)) -> (f64, f64) {
        let (u, v) = (u * self.turn.flips.0, v * self.turn.flips.1);
        (u * self.cos - v * self.sin, u * self.sin + v * self.cos)
    }

    /// A point of the page in the group's axes: `F R(-a) p`.
    pub(super) fn back(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (u, v) = (x * self.cos + y * self.sin, -x * self.sin + y * self.cos);
        (u * self.turn.flips.0, v * self.turn.flips.1)
    }

    pub(super) fn mirrored(&self) -> bool {
        self.turn.flips.0 * self.turn.flips.1 < 0.0
    }
}
