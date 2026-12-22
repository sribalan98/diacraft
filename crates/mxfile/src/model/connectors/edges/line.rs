//! A connector's own frame: where it begins and which way it goes, in inches, so that a place of the page is a place of the connector (the begin is the origin, the end is on the x axis).

/// A connector's own frame: where it begins and which way it goes, in inches, so that a place of the page is a place of the connector (the begin is the origin, the end is on the x axis).
#[derive(Clone, Copy)]
pub(in crate::model) struct Line {
    pub(super) begin: (f64, f64),
    pub(super) end: (f64, f64),
}

impl Line {
    pub(in crate::model) fn width(&self) -> f64 {
        (self.end.0 - self.begin.0).hypot(self.end.1 - self.begin.1)
    }

    /// The direction from the begin to the end, 0 for a connector of no length.
    pub(super) fn angle(&self) -> f64 {
        let a = (self.end.1 - self.begin.1).atan2(self.end.0 - self.begin.0);
        if a.is_finite() { a } else { 0.0 }
    }

    /// A place of the page (inches, y up) in the connector's own frame.
    pub(in crate::model) fn to_frame(self, p: (f64, f64)) -> (f64, f64) {
        let (sin, cos) = self.angle().sin_cos();
        let (dx, dy) = (p.0 - self.begin.0, p.1 - self.begin.1);
        (dx * cos + dy * sin, -dx * sin + dy * cos)
    }
}
