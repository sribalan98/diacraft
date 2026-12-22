//! A shape a move named that its locks held on an axis the move asked for.

use super::MoveLock;

/// A shape a move named that its locks held on an axis the move asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub id: u32,
    /// The name the shape is shown by (its name, else `Sheet.<ID>`).
    pub name: String,
    /// The axes its locks held.
    pub axes: MoveLock,
    /// Whether it did not move at all.
    pub stayed: bool,
}

impl Held {
    /// The words for one shape held: "Sheet.4 is locked against moving left and right, so it moved up or down only".
    pub(super) fn words(&self) -> String {
        let tail = match (self.stayed, self.axes.x, self.axes.y) {
            (true, ..) | (false, true, true) => "so it was left where it was",
            (false, true, false) => "so it moved up or down only",
            (false, false, _) => "so it moved left or right only",
        };
        format!("{} is locked against moving {}, {tail}", self.name, self.axes.words())
    }
}
