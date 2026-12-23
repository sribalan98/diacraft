//! The shapes between a group and a member nested in it ((4)): each ancestor's `ID`, and the sum of their places in the group (each `PinX-LocPinX` and `PinY-LocPinY`), which the member's pose subtracts so that it stands where the group's card says.

/// The shapes between a group and a member nested in it ((4)): each ancestor's `ID`, and the sum of their places in the group (each `PinX-LocPinX` and
/// `PinY-LocPinY`), which the member's pose subtracts so that it stands where the group's card says.
#[derive(Clone, Debug, Default)]
pub(super) struct Chain {
    pub(super) ids: Vec<u32>,
    pub(super) dx: f64,
    pub(super) dy: f64,
}

impl Chain {
    /// What the pose subtracts on an axis: `-(Sheet.<a>!PinX-Sheet.<a>!LocPinX)` for each ancestor.
    pub(super) fn formula(&self, pin: &str, loc: &str) -> String {
        self.ids.iter().map(|a| format!("-(Sheet.{a}!{pin}-Sheet.{a}!{loc})")).collect()
    }
}
