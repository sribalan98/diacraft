//! The layout a file carries.

use super::PER_INCH;
use crate::value::{Bounds, Point};

/// The layout a file carries.
#[derive(Clone, Debug, PartialEq)]
pub struct FileLayout {
    pub(super) bounds: Bounds,
    /// The space round the graph, across and up and down, in points.
    pub(super) pad: (f64, f64),
    /// The centre of each node, in the order of the graph's nodes.
    pub(super) places: Vec<Point>,
}

impl FileLayout {
    /// The point of the page, in inches from its lower left corner, where the layout's `at` is.
    pub fn on_page(&self, at: Point) -> (f64, f64) {
        ((at.x - self.bounds.low.x + self.pad.0) / PER_INCH, (at.y - self.bounds.low.y + self.pad.1) / PER_INCH)
    }

    /// The width and height of the page, in inches.
    pub fn page_size(&self) -> (f64, f64) {
        self.on_page(Point { x: self.bounds.high.x + self.pad.0, y: self.bounds.high.y + self.pad.1 })
    }

    /// The centre of node `at` on the page.
    pub fn centre(&self, at: usize) -> Option<(f64, f64)> {
        self.places.get(at).map(|place| self.on_page(*place))
    }
}
