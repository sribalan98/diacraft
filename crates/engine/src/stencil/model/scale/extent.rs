//! A size a source gives, in millimetres.

/// A size a source gives, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Extent {
    /// A box, width by height.
    Box(f64, f64),
    /// A one-dimensional shape, its ends this far apart.
    Line(f64),
    /// The width alone.
    Width(f64),
}

impl Extent {
    /// The lengths the extent gives, in millimetres, as `(width, height)`; `None` where it gives none.
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the scale table's tests"))]
    pub(crate) fn sides(self) -> (Option<f64>, Option<f64>) {
        match self {
            Extent::Box(w, h) => (Some(w), Some(h)),
            Extent::Line(l) | Extent::Width(l) => (Some(l), None),
        }
    }

    /// The extent with each length times `k`.
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the scale table's tests"))]
    pub(crate) fn times(self, k: f64) -> Extent {
        match self {
            Extent::Box(w, h) => Extent::Box(w * k, h * k),
            Extent::Line(l) => Extent::Line(l * k),
            Extent::Width(w) => Extent::Width(w * k),
        }
    }
}
