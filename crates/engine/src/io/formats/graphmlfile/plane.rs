//! From the plane of a file, in its units with y down, to the page, in inches with y up.

use diacraft_graphml::{Geometry, Point};

use crate::graphpage::cells::PER_INCH;
use crate::graphpage::node::Place;

/// Where the plane lies on the page: the file's place that is the page's upper left, and how high the drawing is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plane {
    left: f64,
    bottom: f64,
}

impl Plane {
    /// The plane of a drawing whose leftmost place is `left` and whose lowest is `bottom`.
    pub(super) fn new(left: f64, bottom: f64) -> Plane {
        Plane { left, bottom }
    }

    /// The point of the page a place of the file is.
    pub(super) fn on_page(&self, (x, y): Point) -> (f64, f64) {
        (inches(x - self.left), inches(self.bottom - y))
    }

    /// Where the box of a node is on the page.
    pub(super) fn place(&self, geometry: &Geometry) -> Place {
        Place { centre: self.on_page(centre(geometry)), size: (inches(geometry.width), inches(geometry.height)) }
    }
}

/// A length of the file in inches: a unit is a point, the size at which the format's own program prints it.
pub(super) fn inches(units: f64) -> f64 {
    units / PER_INCH
}

/// The middle of a box, in the file's units.
pub(super) fn centre(geometry: &Geometry) -> Point {
    (geometry.x + geometry.width * 0.5, geometry.y + geometry.height * 0.5)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/graphmlfile/plane/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/io/formats/graphmlfile/plane/kani_proofs.rs"]
mod kani_proofs;
