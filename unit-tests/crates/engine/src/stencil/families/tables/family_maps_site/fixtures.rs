use super::extra_of;
use crate::stencil::MasterSpec;

/// The behaviour codes of the width handle of a road or a metro line, as the family's tables have it: for the test that holds the hooks' table to them.
pub(in crate::stencil) fn width_handle(spec: &MasterSpec) -> Option<(u8, u8)> {
    let handle = extra_of(spec)?.handles.first()?;
    matches!(handle.tip, "Modify Road Width" | "Modify Metro Line Width").then_some((handle.xcon, handle.ycon))
}

/// Whether `id` is a master of this family.
pub(in crate::stencil) fn owns(id: &str) -> bool {
    super::tables::NAMES.iter().any(|(own, _)| *own == id)
}
