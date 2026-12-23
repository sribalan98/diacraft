//! How the shapes of a set go while a handle of their combined box is dragged: each shape as `shape.resize` with `ids` leaves it, so that the
//! preview is what the release does. The rule is the engine's (`draw::set_factors`): the shape's middle goes where the stretch of the joint box puts it, its own width and height
//! are scaled by the lengths the stretch gives its own axes (a kept axis by 1, a shape locked in proportion by the same factor on both), it keeps its angle, and a shape whose locks
//! leave it alone stays where it is. A one-dimensional shape is carried by the stretch.

mod go;

pub(in crate::edit) use go::Go;

use diacraft_engine::draw::set_factors;

use crate::edit::geom::P;
use crate::edit::scene::{Item, Kind};

/// The stretch that takes the joint box (its lower left `lo`) to the box the handle makes (its lower left `nlo`): the factors along the page's axes.
#[derive(Clone, Copy, Debug)]
pub(in crate::edit) struct Stretch {
    pub lo: P,
    pub nlo: P,
    pub s: (f64, f64),
}

impl Stretch {
    /// Where the stretch puts a point of the page.
    pub fn map(&self, p: P) -> P {
        (self.nlo.0 + (p.0 - self.lo.0) * self.s.0, self.nlo.1 + (p.1 - self.lo.1) * self.s.1)
    }

    /// What the stretch does to `item`.
    pub fn go(&self, item: &Item) -> Go {
        let one_d = item.kind == Kind::Connector;
        let radians = item.degrees.to_radians();
        match set_factors(one_d, item.size_locks, radians, self.s) {
            None => Go::Stays,
            Some(_) if one_d => Go::Carried,
            Some((fx, fy)) => {
                let from = ((item.corners[0].0 + item.corners[2].0) / 2.0, (item.corners[0].1 + item.corners[2].1) / 2.0);
                Go::Sized { from, to: self.map(from), radians, fx, fy }
            }
        }
    }
}
