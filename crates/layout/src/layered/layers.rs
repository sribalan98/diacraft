//! The points of each layer in their order.

/// The points of each layer in their order.
pub(super) struct Layers {
    pub(super) lay: Vec<u32>,
    /// Where each layer starts in `lay`.
    pub(super) start: Vec<usize>,
}

impl Layers {
    pub(super) fn layer(&self, l: usize) -> &[u32] {
        let (Some(&a), Some(&b)) = (self.start.get(l), self.start.get(l + 1)) else { return &[] };
        self.lay.get(a..b).unwrap_or_default()
    }
}
