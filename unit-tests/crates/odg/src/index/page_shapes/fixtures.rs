use super::PageShapes;

impl PageShapes {
    /// How many shapes of the page had items that tier 3 found stale.
    pub fn stale_shapes(&self) -> usize {
        self.stale.len()
    }
}
