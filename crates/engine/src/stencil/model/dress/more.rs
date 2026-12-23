//! The extras of a master: `More::NONE` for a plain one.

use super::Dress;

/// The extras of a master: `More::NONE` for a plain one.
pub(crate) struct More {
    /// What the master wears.
    pub dress: Option<&'static Dress>,
    /// A master that the window and the listing leave out, as a stencil file's hidden master is: the custom line end is one.
    pub hidden: bool,
    /// The ids of other built-in masters that [`crate::stencil::ensure_master`] copies in first (a composition connector brings its line end).
    pub brings: &'static [&'static str],
}

impl More {
    /// A master with no extras: a master of the first seven stencils that people do not join, and the stubs of the second batch.
    pub(crate) const NONE: More = More { dress: None, hidden: false, brings: &[] };

    /// A master that holds `ObjType` 1 and nothing else ([`Dress::PLACEABLE`]): a shape people join.
    pub(crate) const PLACEABLE: More = More { dress: Some(&Dress::PLACEABLE), hidden: false, brings: &[] };
}
