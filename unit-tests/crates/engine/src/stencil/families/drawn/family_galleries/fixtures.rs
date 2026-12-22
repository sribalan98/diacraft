use super::PARTS;

/// The ids of the six parts, in order.
pub(in crate::stencil) fn own_ids() -> impl Iterator<Item = &'static str> {
    PARTS.iter().map(|part| part.0)
}
