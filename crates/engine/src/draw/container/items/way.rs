//! Which way the items of a classifier lie: `User.msvSDListDirection`, 0 left to right, 1 right to left, 2 top to bottom, 3 bottom to top.

/// Which way the items of a classifier lie: `User.msvSDListDirection`, 0 left to right, 1 right to left, 2 top to bottom, 3 bottom to top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Right,
    Left,
    Down,
    Up,
}

impl Way {
    pub(super) fn of(n: Option<f64>) -> Way {
        match n {
            Some(0.0) => Way::Right,
            Some(1.0) => Way::Left,
            Some(3.0) => Way::Up,
            _ => Way::Down,
        }
    }

    pub(super) fn number(self) -> f64 {
        match self {
            Way::Right => 0.0,
            Way::Left => 1.0,
            Way::Down => 2.0,
            Way::Up => 3.0,
        }
    }

    pub(super) fn vertical(self) -> bool {
        matches!(self, Way::Down | Way::Up)
    }

    /// Where a point lies along the way, increasing in the order of the items (the page's y axis is up).
    pub(super) fn along(self, (x, y): (f64, f64)) -> f64 {
        match self {
            Way::Right => x,
            Way::Left => -x,
            Way::Down => -y,
            Way::Up => y,
        }
    }
}
