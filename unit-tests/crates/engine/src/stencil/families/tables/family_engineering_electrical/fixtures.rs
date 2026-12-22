use super::FIGURES;
use super::look::Ee;

/// Every master of the family, with its facts, in DiaCraft's order.
pub(in crate::stencil) fn all() -> impl Iterator<Item = &'static Ee> {
    FIGURES.iter().flat_map(|(facts, _)| facts.iter())
}
