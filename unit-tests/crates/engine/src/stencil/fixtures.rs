//! Builders and the registered stencils for the tests of the stencil module.

use diacraft_doc::Master;

use super::{MasterSpec, StencilSpec, Units, build_master_in, stencil_spec};

/// Every registered stencil, shipped or not, in catalogue order: for the catalogue's own tests, which hold the registration to its rules before a family fills it.
pub(crate) fn registered() -> &'static [StencilSpec] {
    &stencil_spec::ALL_STENCILS
}

/// The master `spec` describes, as it is written into a US drawing under `id`: what the catalogue's tests read.
pub(in crate::stencil) fn build_master(spec: &MasterSpec, id: u32) -> Master {
    build_master_in(spec, id, Units::Us)
}
