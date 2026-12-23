//! Test entry points of the flattening.

use diacraft_doc::Document;
use diacraft_odg::ShapeIndex;

use super::{Basis, Flat, Flattened, Work, flatten_on};

/// [`flatten`] into a package with a [`Work`] of the caller's: the steps are counted in it whether the flattening ends or is refused, and a cap of its own holds. The
/// tests of what a flattening costs use it.
pub(crate) fn flatten_counted(doc: &Document, held: &ShapeIndex, before: &Flattened, work: &mut Work) -> Result<Flat, String> {
    flatten_on(doc, Basis::File(held, false), before, work)
}
