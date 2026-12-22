use super::extra_of;
use crate::stencil::MasterSpec;

/// Whether the family's tables make `spec` a marker that measures from a reference point: for the test that holds the hooks' table to them.
pub(in crate::stencil) fn measures(spec: &MasterSpec) -> bool {
    extra_of(spec).is_some_and(|extra| extra.measure)
}

/// Whether `id` is a master of this family.
pub(in crate::stencil) fn owns(id: &str) -> bool {
    super::tables::NAMES.iter().any(|(own, _)| *own == id)
}
