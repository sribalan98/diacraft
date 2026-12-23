//! What a stretch does to one shape of the set.

use crate::edit::geom::P;

use super::Stretch;

/// What a stretch does to one shape of the set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) enum Go {
    /// Its locks leave it alone: neither sized nor moved.
    Stays,
    /// A one-dimensional shape: every place of it is carried by the stretch.
    Carried,
    /// Its middle goes from `from` to `to` and its own width and height (the axes `radians` turns them to) are scaled by `fx` and `fy`.
    Sized { from: P, to: P, radians: f64, fx: f64, fy: f64 },
}

impl Go {
    /// Where a point of the page that belongs to the shape (its outline, a corner) goes.
    pub fn point(self, stretch: &Stretch, p: P) -> P {
        match self {
            Go::Stays => p,
            Go::Carried => stretch.map(p),
            Go::Sized { from, to, radians, fx, fy } => {
                let (s, c) = radians.sin_cos();
                let d = (p.0 - from.0, p.1 - from.1);
                // Along the shape's own axes, scaled there, and back to the page's.
                let (u, v) = ((d.0 * c + d.1 * s) * fx, (-d.0 * s + d.1 * c) * fy);
                (to.0 + u * c - v * s, to.1 + u * s + v * c)
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/drags/set_stretch/go/tests.rs"]
mod tests;
