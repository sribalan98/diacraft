use super::{org_of, spec};
use crate::stencil::MasterSpec;

/// The family and the kind the tables give `spec`: for the test that holds `hooks::org`'s answer from the identity to them.
pub(in crate::stencil) fn tables_of(spec: &MasterSpec) -> Option<(spec::Look, spec::Kind)> {
    org_of(spec).map(|org| (org.look, org.kind))
}
