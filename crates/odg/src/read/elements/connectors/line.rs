//! The connector's own frame: its begin and end on the page (inches, y up), and the frame they make (the begin is the frame's origin and the x axis runs to the end).

/// The connector's own frame: its begin and end on the page (inches, y up), and the frame they make (the
/// begin is the frame's origin and the x axis runs to the end).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    pub begin: (f64, f64),
    pub end: (f64, f64),
    pub unit: Option<&'static str>,
}

impl Line {
    pub(super) fn angle(&self) -> f64 {
        let a = (self.end.1 - self.begin.1).atan2(self.end.0 - self.begin.0);
        if a.is_finite() { a } else { 0.0 }
    }

    /// A point of the page (inches, y up) in the frame.
    pub(super) fn to_frame(self, p: (f64, f64)) -> (f64, f64) {
        let (s, c) = self.angle().sin_cos();
        let (dx, dy) = (p.0 - self.begin.0, p.1 - self.begin.1);
        (dx * c + dy * s, -dx * s + dy * c)
    }
}
