//! What `data_graphic.remove` took off.

/// What `data_graphic.remove` took off.
#[derive(Debug, Default)]
pub struct Removed {
    /// The design graphics, in document order, then the members of the graphics of definitions.
    pub graphics: Vec<u32>,
    /// The shapes whose graphics of a definition were taken off, in the order named.
    pub shapes: Vec<u32>,
}

impl Removed {
    pub fn changed(&self) -> bool {
        !(self.graphics.is_empty() && self.shapes.is_empty())
    }
}
