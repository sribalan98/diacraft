//! One part of the diagram laid out: the middle of each shape, and the lane of each connector.

use super::{Lane, P};

/// One part of the diagram laid out: the middle of each shape, and the lane of each connector.
pub(crate) struct Laid {
    pub at: Vec<P>,
    pub lanes: Vec<Lane>,
}

impl Laid {
    /// A layout that keeps no lanes.
    pub(crate) fn places(at: Vec<P>, edges: usize) -> Laid {
        Laid { at, lanes: vec![Lane::default(); edges] }
    }

    /// Every place it holds, the shapes' and the lanes'.
    pub(crate) fn each(&mut self) -> impl Iterator<Item = &mut P> {
        self.at.iter_mut().chain(self.lanes.iter_mut().flat_map(Lane::each))
    }

    /// The places of the lanes.
    pub(crate) fn lane_points(&self) -> impl Iterator<Item = &P> {
        self.lanes.iter().flat_map(Lane::points)
    }
}
