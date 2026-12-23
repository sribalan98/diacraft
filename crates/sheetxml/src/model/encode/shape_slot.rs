//! The slot of a shape: what it holds for another format and the part its relationship ids belong to.

use diacraft_container::xml::El;
use diacraft_doc::Shape;

use super::super::CodecError;
use super::super::vocab::at;
use super::Encoder;

impl Encoder<'_> {
    /// Writes the slot of `shape` into its element `e`: the part its relationship ids belong to ([`Shape::rel_source`]) as an attribute, and the rest as the `ext` child.
    pub(super) fn shape_slot(&mut self, e: &mut El, shape: &Shape) -> Result<(), CodecError> {
        self.put_req(e, at::REL_SOURCE, shape.rel_source().unwrap_or_default())?;
        let mut keyed = Self::keyed_unknowns(shape.ext.get().map(|d| &d.native));
        self.ext_slot(e, &shape.ext, |enc, o, el| enc.odf_shape(o, el, &mut keyed))
    }
}
