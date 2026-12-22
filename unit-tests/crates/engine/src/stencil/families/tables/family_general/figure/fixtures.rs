use super::Facts;

impl Facts {
    /// The size in the US file, in inches: the one the spec gives, and the metric size where it gives none (ours: an unknown US size stays unknown in the facts, and a drop
    /// on a US page takes the metric size until a tester reads it).
    pub(in crate::stencil) fn us_inches(&self) -> (f64, f64) {
        self.us_in.map_or_else(|| self.metric_inches(), |(w, h, _)| (w, h))
    }

    /// A one-dimensional figure with no height of its own.
    pub(in crate::stencil) fn flat(&self) -> bool {
        self.one_d() && self.metric_mm.1 == 0.0
    }
}
