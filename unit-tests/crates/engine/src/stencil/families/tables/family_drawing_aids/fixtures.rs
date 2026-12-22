use super::{STENCIL_NAMES, entry_of};
use crate::stencil::MasterSpec;

/// Whether the master `id` is one of this family's (its stencils' ids are its first part): the family's own tests hold its sizes and identities.
pub(crate) fn owns(id: &str) -> bool {
    id.split_once('.').is_some_and(|(stencil, _)| STENCIL_NAMES.iter().any(|(known, _)| *known == stencil))
}

/// Whether the specs record the master `spec`: what `hooks::fields` takes from its id.
pub(in crate::stencil) fn holds_facts(spec: &MasterSpec) -> bool {
    entry_of(spec).is_some()
}

/// The family's mark of no size, as its source gives it: Centerline, 0 by 0 (M5).
pub(crate) fn sizeless(id: &str) -> bool {
    id == "dimensioning-engineering.centerline"
}
