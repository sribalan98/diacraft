//! The shapes and the connectors between them.

use super::Error;

/// The most shapes one layout places.
pub const MAX_NODES: usize = 100_000;

/// The most connectors one layout reads (each joins two of the shapes).
pub const MAX_EDGES: usize = 400_000;

/// One shape: its box and where its middle is now. Lengths are the caller's unit (the engine gives drawing units), `y` runs up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub width: f64,
    pub height: f64,
    /// The middle of the box now. The layout starts from this order, so a diagram is changed no more than its connectors ask.
    pub x: f64,
    pub y: f64,
}

/// The shapes and the connectors between them. A connector goes **from** its begin **to** its end; one that joins a shape to itself, and a repeated one, are
/// harmless and ignored.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    /// `(from, to)`, each an index of `nodes`.
    pub edges: Vec<(u32, u32)>,
}

impl Graph {
    /// Checks what [`crate::layout`] needs before it allocates anything: the counts within [`MAX_NODES`] and [`MAX_EDGES`], every size and place a number
    /// (a size is cut to `0..=MAX_SIZE`), and every end of a connector a shape.
    pub(crate) fn check(&self) -> Result<(), Error> {
        if self.nodes.len() > MAX_NODES {
            return Err(Error::TooLarge(format!("a layout places at most {MAX_NODES} shapes; this diagram has {}", self.nodes.len())));
        }
        if self.edges.len() > MAX_EDGES {
            return Err(Error::TooLarge(format!("a layout reads at most {MAX_EDGES} connectors; this diagram has {}", self.edges.len())));
        }
        for (i, n) in self.nodes.iter().enumerate() {
            if !(n.width.is_finite() && n.height.is_finite() && n.x.is_finite() && n.y.is_finite()) {
                return Err(Error::Invalid(format!("shape {i} has a size or a place that is not a number")));
            }
        }
        let count = self.nodes.len();
        if let Some((a, b)) = self.edges.iter().find(|(a, b)| (*a as usize) >= count || (*b as usize) >= count) {
            return Err(Error::Invalid(format!("a connector joins shape {a} to shape {b}, and the diagram has {count} shapes")));
        }
        Ok(())
    }
}
