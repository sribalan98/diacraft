//! The nearest of draw.io's four gradient directions to a whole number of quarter turns.

/// The direction a gradient turned clockwise by `quarter` quarter turns has: 0 east, 1 south, 2 west and the rest north.
pub(super) fn direction(quarter: i64) -> &'static str {
    match quarter % 4 {
        0 => "east",
        1 => "south",
        2 => "west",
        _ => "north",
    }
}
