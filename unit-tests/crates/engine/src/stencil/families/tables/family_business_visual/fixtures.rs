use super::TABLES;

/// The ids of the family's masters.
pub(in crate::stencil) fn own_ids() -> impl Iterator<Item = &'static str> {
    TABLES.iter().flat_map(|(_, facts, ..)| facts.iter()).map(|f| f.id)
}
