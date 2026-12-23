use super::FIGURES;

/// Whether master `id` holds a US size of its own (`Sizes::Variants`): the four masters of the part and assembly pages and the census's copies (the specs' M5).
pub(in crate::stencil) fn has_us_size(id: &str) -> bool {
    FIGURES.iter().flat_map(|(facts, _)| facts.iter()).any(|e| e.facts.id == id && e.facts.us_in.is_some())
}

/// The two masters whose source gives them no size along one side: Junction dot, a 1-D mark of no length, and General joint, a mark of no width.
pub(in crate::stencil) fn sizeless(id: &str) -> bool {
    matches!(id, "me-fluid-power-valve-assembly.junction-dot" | "pe-valves-fittings.general-joint")
}
