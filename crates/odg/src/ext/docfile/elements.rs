//! Which page and which shape of the file, as it is now, each page and each shape of the model is.

use crate::index::{PageShapes, ShapeIndex};
use crate::write::Structure;

/// Which page and which shape of the file, as it is now, each page and each shape of the model is. **The model's `ID`s are not the ones the file read again gives**: a
/// shape put last, taken out or added since the file was read has its place in the file, and the reader numbers the shapes of the file by those places, so a group is the same group
/// in the two models by the element it is in the file, and never by its `ID`. (A save compares the pages and the shapes by it: [`Structure::matched`], and the ordinals of the two
/// indexes.) A group found by its `ID` in the file read again was another shape, or none, for any model whose shapes had moved in a save before: a drawing saved and saved again was refused
/// for a group whose data was the markup's own.
#[derive(Clone, Copy)]
pub(crate) struct Elements<'a> {
    /// What the model did to the pages: which page of the file each page of the model is ([`Structure::matched`]).
    pub st: &'a Structure,
    /// The index the caller holds: the element of each shape of the model, by the model's `ID`.
    pub held: &'a ShapeIndex,
    /// The index reading the file again gives: the element of each shape of `base`, by the `ID` the reader numbered it with.
    pub fresh: &'a ShapeIndex,
}

impl<'a> Elements<'a> {
    /// The page of the file that the page `at` of the model is: its place (in `base`, and in both indexes), and the entries of the two indexes for it. `None` for a page the file lacks.
    pub(super) fn page(&self, at: usize) -> Option<(usize, &'a PageShapes, &'a PageShapes)> {
        let place = self.st.matched.get(at).copied().flatten()?;
        Some((place, self.held.page(place)?, self.fresh.page(place)?))
    }
}
