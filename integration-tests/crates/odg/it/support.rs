//! The integration tests of `support`.

pub(crate) mod build;
pub(crate) mod carry_model;
pub(crate) mod drawing;
pub(crate) use diacraft_testkit_base::zip as zipbuild;

/// An honest stored entry, made by MS-DOS version 2.0 as the tests' archives were.
pub(crate) fn item_stored(name: &str, content: &[u8]) -> zipbuild::Item {
    zipbuild::Item { made_by: 20, ..zipbuild::Item::stored(name, content) }
}

/// An honest deflated entry, made by MS-DOS version 2.0 as the tests' archives were.
pub(crate) fn item_deflated(name: &str, content: &[u8]) -> zipbuild::Item {
    zipbuild::Item { made_by: 20, ..zipbuild::Item::deflated(name, content) }
}
