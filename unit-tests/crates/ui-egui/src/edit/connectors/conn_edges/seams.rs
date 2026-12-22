//! The edge the window picks at a place of the page, as the tests read it, behind the `test-support` feature.

use crate::app::DiacraftApp;

use super::{Facts, nearest_edge};

impl DiacraftApp {
    /// The edge the window picks at a place of the page, in inches: (the shape, the edge) nearest it within the pointer's reach at the zoom, `None` for a place near none. For tests and agents.
    pub fn connection_edge_at(&self, at: (f64, f64)) -> Option<(u32, u32)> {
        let reach = self.connection_reach()?;
        match &*self.connection_facts().ok()? {
            Facts::Read(shapes) => nearest_edge(shapes, at, reach),
            Facts::Unread => None,
        }
    }
}
