//! Which part of the subject was pulled: a point, or on a box the low edge (left, bottom), the middle, or the high edge (right, top).

/// Which part of the subject was pulled: a point, or on a box the low edge (left, bottom), the middle, or the high edge (right, top).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Point,
    Low,
    Middle,
    High,
}

impl Anchor {
    /// The word a command gives it.
    pub fn name(self) -> &'static str {
        match self {
            Anchor::Point => "point",
            Anchor::Low => "low",
            Anchor::Middle => "middle",
            Anchor::High => "high",
        }
    }
}
