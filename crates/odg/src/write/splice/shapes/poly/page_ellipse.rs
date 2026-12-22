//! `Conjugate` on the page: the centre and the two half-diameters taken through the shape's map, so that the parameter of a point is the same.

/// `Conjugate` on the page: the centre and the two half-diameters taken through the shape's map, so that the parameter of a point is the same.
#[derive(Clone, Copy, Debug)]
pub(super) struct PageEllipse {
    pub(super) centre: (f64, f64),
    pub(super) u: (f64, f64),
    pub(super) v: (f64, f64),
}

impl PageEllipse {
    pub(super) fn point(&self, t: f64) -> (f64, f64) {
        let (s, c) = t.sin_cos();
        (self.centre.0 + self.u.0 * c + self.v.0 * s, self.centre.1 + self.u.1 * c + self.v.1 * s)
    }

    /// The derivative of [`Self::point`] by `t`.
    pub(super) fn tangent(&self, t: f64) -> (f64, f64) {
        let (s, c) = t.sin_cos();
        (self.v.0 * c - self.u.0 * s, self.v.1 * c - self.u.1 * s)
    }
}
