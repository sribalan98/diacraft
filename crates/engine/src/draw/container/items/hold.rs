//! How a classifier holds a point: in its box, or in the band below it.

/// How a classifier holds a point: in its box, or in the band below it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hold {
    pub(super) band: bool,
    /// The area of the box, or how far below the bottom edge the point is.
    pub(super) measure: f64,
}

impl Hold {
    /// Whether this hold takes a shape from `other`: a box beats a band; of two boxes the smaller wins, and of two bands the one whose bottom edge is nearer (our reading).
    pub(super) fn beats(self, other: Hold) -> bool {
        if self.band != other.band {
            return !self.band;
        }
        self.measure < other.measure
    }
}
