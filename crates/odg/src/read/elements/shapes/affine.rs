//! An affine map of the page (y down, inches): `x' = a x + c y + e`, `y' = b x + d y + f`.

/// An affine map of the page (y down, inches): `x' = a x + c y + e`, `y' = b x + d y + f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Affine {
    pub(crate) a: f64,
    pub(crate) b: f64,
    pub(crate) c: f64,
    pub(crate) d: f64,
    pub(crate) e: f64,
    pub(crate) f: f64,
}

impl Affine {
    pub(crate) const IDENTITY: Affine = Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };

    pub(crate) fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }

    /// `then` after `self`.
    pub(crate) fn then(&self, then: &Affine) -> Affine {
        Affine {
            a: then.a * self.a + then.c * self.b,
            b: then.b * self.a + then.d * self.b,
            c: then.a * self.c + then.c * self.d,
            d: then.b * self.c + then.d * self.d,
            e: then.a * self.e + then.c * self.f + then.e,
            f: then.b * self.e + then.d * self.f + then.f,
        }
    }
}
