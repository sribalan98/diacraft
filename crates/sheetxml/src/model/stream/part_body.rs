//! What a page part and a master part hold under their root alike.

use std::sync::Arc;

use diacraft_doc::{Connects, Kept, Passthrough, RawAttrs, ShapeList, Sheet};

/// What a page part and a master part hold under their root alike. What differs is the attributes of the root and the extension slot of the tail, which each writes itself.
pub(super) struct PartBody<'p> {
    /// What a newer build wrote on the root: its unknown nodes go among the children.
    pub(super) native: Option<&'p Kept>,
    pub(super) sheet: &'p Arc<Sheet>,
    pub(super) shapes: &'p ShapeList,
    pub(super) connects: &'p Connects,
    /// The attributes of the object that the model has no field for: the tail.
    pub(super) raw: &'p RawAttrs,
    /// The nodes of the object that the model has no field for: the tail.
    pub(super) passthrough: &'p Passthrough,
}
