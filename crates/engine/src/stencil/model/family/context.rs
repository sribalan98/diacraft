//! What differs for a master in one stencil that lists it (ours).

use super::ShapeChange;
use crate::stencil::meta::Sizes;

/// What differs for a master in one stencil that lists it (ours). The master a drawing holds is the one definition's; what differs is written on the **instance** a drop from this
/// stencil makes.
#[derive(Clone, Copy)]
pub(crate) struct Context {
    /// The layers a drop from this stencil puts the shape on, where they differ from the master's.
    pub layers: Option<&'static [&'static str]>,
    /// The sizes this stencil's sources give, where they differ: a listing of this stencil says them.
    pub sizes: Option<Sizes>,
    /// The cells the instance holds of its own: style, handles, locks, ends or size. It is called with the units of the page, after the drop: a length it writes on a page beyond the range of
    /// eight it multiplies by the shape's `DropOnPageScale` itself.
    pub instance: Option<ShapeChange>,
}

impl Context {
    /// A context that changes nothing: the base of a table.
    pub(crate) const NONE: Context = Context { layers: None, sizes: None, instance: None };
}
