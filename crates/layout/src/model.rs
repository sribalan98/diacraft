//! What a layout takes and gives: the graph, the settings and the refusals.

mod error;
mod graph;
mod org_settings;
mod settings;
mod side;
pub(crate) mod work;

pub use error::Error;
pub use graph::{Graph, MAX_EDGES, MAX_NODES, Node};
pub use org_settings::{OrgSettings, Spread};
pub use settings::{Align, Settings, Style};
pub use side::Side;
pub use work::{MAX_WORK, Work};

#[cfg_attr(not(kani), expect(unused_imports, reason = "the proof harness reads it through this module"))]
pub(crate) use work::charged;

/// The most stand-in nodes a flowchart makes for the layers its connectors cross: a connector that runs over `k` layers has `k - 1` of them.
pub(crate) const MAX_DUMMIES: usize = 400_000;

/// The most a size or a gap is taken as, in the caller's unit: past it, the sum of 100,000 of them could not be a number.
pub const MAX_SIZE: f64 = 1.0e7;

/// The way a flow runs, which is the way the connectors point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    TopToBottom,
    BottomToTop,
    LeftToRight,
    RightToLeft,
}

/// A size as a layout uses it: not below 0, not above [`MAX_SIZE`].
pub(crate) fn size(v: f64) -> f64 {
    v.clamp(0.0, MAX_SIZE)
}
