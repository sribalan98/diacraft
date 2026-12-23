use super::FIGURES;
use super::look::Sys;

/// Every master of the family, with its facts, in DiaCraft's order.
pub(in crate::stencil) fn all() -> impl Iterator<Item = &'static Sys> {
    FIGURES.iter().flat_map(|(facts, _)| facts.iter())
}
