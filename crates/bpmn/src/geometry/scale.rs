//! How a page carries the places of a diagram: its extent, and the units in an inch.

use super::Extent;
use crate::model::{Frame, Point};
use crate::raw::Bounds;

/// The space round the drawing on the page, in inches.
pub(crate) const MARGIN: f64 = 0.5;

/// How a page carries the places of a diagram: its extent, and the units in an inch.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scale {
    least: Point,
    most: Point,
    units: f64,
}

impl Scale {
    pub(crate) fn new(extent: &Extent, units: f64) -> Scale {
        let (least, most) = extent.held.unwrap_or_default();
        Scale { least, most, units }
    }

    /// The point of the page for a point of the diagram.
    pub(crate) fn point(&self, (x, y): Point) -> Point {
        // The y of a page goes up: the lowest point of the diagram is the one a margin above its foot.
        (across(x, self.least.0, self.units), across(self.most.1, y, self.units))
    }

    pub(crate) fn length(&self, units: f64) -> f64 {
        units / self.units
    }

    pub(crate) fn frame(&self, bounds: &Bounds) -> Frame {
        let centre = self.point((bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0));
        Frame { centre, size: (self.length(bounds.width), self.length(bounds.height)) }
    }

    /// The upper left corner of the drawing on the page.
    pub(crate) fn corner(&self) -> Point {
        self.point((self.least.0, self.least.1))
    }

    /// The size of the page.
    pub(crate) fn page(&self) -> (f64, f64) {
        (self.length(self.most.0 - self.least.0) + 2.0 * MARGIN, self.length(self.most.1 - self.least.1) + 2.0 * MARGIN)
    }
}

/// A place along x on the page, for the place `x` of a diagram whose least is `least`.
pub(crate) fn across(x: f64, least: f64, units: f64) -> f64 {
    (x - least) / units + MARGIN
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/bpmn/src/geometry/scale/kani_proofs.rs"]
mod kani_proofs;
