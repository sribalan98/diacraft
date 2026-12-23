//! A position a run asks for, as far as it says.

/// A position a run asks for, as far as it says.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Ask {
    pub(super) x: Option<f64>,
    pub(super) y: Option<f64>,
    /// A move of 0 is one an element asks for: it takes the place of one asked around it.
    pub(super) dx: Option<f64>,
    pub(super) dy: Option<f64>,
    /// The last of the `x` list, and whether it had more than one.
    pub(super) last: Option<(f64, bool)>,
}

impl Ask {
    pub(super) fn moves(&self) -> bool {
        self.x.is_some() || self.y.is_some() || [self.dx, self.dy].into_iter().flatten().any(|d| d != 0.0)
    }

    /// `inner`'s positions over these.
    pub(super) fn then(self, inner: Ask) -> Ask {
        Ask { x: inner.x.or(self.x), y: inner.y.or(self.y), dx: inner.dx.or(self.dx), dy: inner.dy.or(self.dy), last: inner.last.or(self.last) }
    }
}
