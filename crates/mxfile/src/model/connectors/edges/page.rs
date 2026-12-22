//! What the connectors of one page share while they are made.

use std::collections::HashMap;

use diacraft_doc::Connect;

use crate::model::connectors::points::{Added, Grid};
use crate::model::drawing::pages::Bounds;
use crate::read::geom::{Pt, Rect};

/// What the connectors of one page share while they are made.
pub(in crate::model) struct Page {
    /// The `Connect` rows of the page, in the order of the connectors, the begin before the end.
    pub(in crate::model) connects: Vec<Connect>,
    /// The grid of connection rows of each shape a fixed end names, by the shape's cell.
    pub(in crate::model) grids: HashMap<usize, Grid>,
    /// Whether each shape that has been asked is a group.
    pub(in crate::model) groups: HashMap<usize, bool>,
    /// How many labels are tied to a connector on this page.
    pub(super) tied: usize,
    /// The walk's drawing bounds, extended as labels are placed on the resolved routes.
    pub(in crate::model) bounds: Bounds,
}

impl Page {
    pub(in crate::model) fn new(bounds: Bounds) -> Page {
        Page { connects: Vec::new(), grids: HashMap::new(), groups: HashMap::new(), tied: 0, bounds }
    }

    pub(super) fn label_box(&mut self, centre: Pt, width: f64, height: f64, rotation: f64) {
        self.bounds.turned(Rect { x: centre.x - width * 0.5, y: centre.y - height * 0.5, width, height }, rotation);
    }

    /// The rows the reader adds to the shape of cell `index`, in the order of their `IX`.
    pub(in crate::model) fn take_added(&mut self, index: usize) -> Vec<Added> {
        self.grids.remove(&index).map(|g| g.added).unwrap_or_default()
    }
}
