//! The room a style keeps round its words, in units.

/// The room a style keeps round its words, in units.
#[derive(Clone, Copy)]
pub(super) struct Room {
    pub(super) left: f64,
    pub(super) top: f64,
    pub(super) right: f64,
    pub(super) foot: f64,
}

impl Room {
    pub(super) const fn new(left: f64, top: f64, right: f64, foot: f64) -> Room {
        Room { left, top, right, foot }
    }
}
