//! Fixtures for the run writer's tests: no palette and room for as many paragraphs as a test makes.

/// Room for as many paragraphs as a test makes.
pub(crate) fn all_the_room() -> u64 {
    u64::MAX
}

/// A palette that holds nothing: a colour cell that is not `#rrggbb` is then refused.
pub(crate) fn no_palette(_: i64) -> Option<String> {
    None
}
