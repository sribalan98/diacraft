use super::NAMES;

/// The kinds the function knows, with the node each gives: for the tests and the wizard's documentation.
pub(in crate::stencil) fn known() -> impl Iterator<Item = &'static str> {
    NAMES.iter().map(|(stem, _)| *stem)
}
