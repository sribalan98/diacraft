//! One side of the walk: its tree and its path steps.

use super::{Flat, Seg};

/// One side of the walk: its tree and its path steps.
pub(super) struct Side<'f, 't> {
    pub(super) flat: &'f Flat<'t>,
    pub(super) segs: Vec<Seg<'t>>,
}

impl<'t> Side<'_, 't> {
    /// A step for the child at `index` (whose place is `place`) under the step `parent`.
    pub(super) fn step(&mut self, parent: usize, index: usize, place: (usize, bool)) -> usize {
        let name = self.flat.el(index).map_or("", |el| el.name.as_str());
        self.segs.push(Seg { parent, name, label: self.flat.label(index), ordinal: place.0, indexed: place.1 });
        self.segs.len() - 1
    }
}
