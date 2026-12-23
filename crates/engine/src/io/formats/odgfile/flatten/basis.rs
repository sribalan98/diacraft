//! What says which shapes of a drawing are the file's, and so are not flattened.

use super::PageBasis;
use diacraft_odg::ShapeIndex;

/// What says which shapes of a drawing are the file's, and so are not flattened.
#[derive(Clone, Copy)]
pub(crate) enum Basis<'a> {
    /// **The file the drawing stands on** (a save into an `.odg`): the index maps the shapes of the file, and every other shape is new. The flag says the file is a flat one (`.fodg`), which has no
    /// document file of DiaCraft's to carry a page cell no attribute holds.
    File(&'a ShapeIndex, bool),
    /// **No file** (a save from the model alone, `diacraft_odg::write_with(doc, None, ..)`): every shape is new to the package that is made, so the file's own are told by
    /// what they hold. **A shape that holds ODF data is in the form a file gives** (it was read from an `.odg`, directly or through a `.diacraft` file: explicit geometry, constants, and
    /// the held names, values and units the writer writes back while their stamps hold), and is left as it is but for the colours a person chose; a shape that holds none was made by
    /// the engine, and is flattened as a new shape of a file is.
    Model,
}

impl<'a> Basis<'a> {
    /// What the basis says of the page at `at`: `None` for a page the file's index does not hold (the page is left as it is).
    pub(super) fn of_page(self, at: usize) -> Option<PageBasis<'a>> {
        match self {
            Basis::File(index, _) => index.page(at).map(PageBasis::Index),
            Basis::Model => Some(PageBasis::Model),
        }
    }
}
