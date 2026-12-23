//! The choices of the Connectors menu.

/// The choices of the Connectors menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleChoice {
    RightAngle,
    Straight,
    Curved,
}

impl StyleChoice {
    /// The route style and the appearance the choice writes.
    pub(super) fn cells(self) -> (f64, f64) {
        match self {
            StyleChoice::RightAngle => (1.0, 1.0),
            StyleChoice::Straight => (2.0, 1.0),
            StyleChoice::Curved => (1.0, 2.0),
        }
    }
}
