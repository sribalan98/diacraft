//! The mapping of a scene's box onto the paper of a page.

use super::{Bounds, Point};
use crate::{ImportError, Limits, scene::bad_number};

#[derive(Debug, Clone, Copy)]
pub(crate) struct PageTransform {
    bounds: Bounds,
    width: f64,
    height: f64,
}

impl PageTransform {
    pub fn for_bounds(bounds: Bounds, limits: &Limits) -> Result<Self, ImportError> {
        let width = (bounds.max.x - bounds.min.x).max(1.0) + 48.0;
        let height = (bounds.max.y - bounds.min.y).max(1.0) + 48.0;
        let max = limits.max_page_extent.min(1_000_000.0);
        if !width.is_finite() || !height.is_finite() || width > max || height > max {
            return Err(bad_number());
        }
        Ok(Self { bounds, width, height })
    }
    pub fn map(&self, p: Point) -> Result<Point, ImportError> {
        let q = Point { x: page_axis(p.x - self.bounds.min.x), y: page_axis(self.bounds.max.y - p.y) };
        if !q.x.is_finite() || !q.y.is_finite() {
            return Err(bad_number());
        }
        Ok(q)
    }
    pub fn page_inches(&self) -> (f64, f64) {
        (self.width / 96.0, self.height / 96.0)
    }
}

/// Chosen source-unit mapping; one finite displacement, with the fixed margin.
pub(crate) fn page_axis(delta: f64) -> f64 {
    (delta + 24.) / 96.
}
