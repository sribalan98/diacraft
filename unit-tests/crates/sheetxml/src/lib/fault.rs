//! The collision hook for tests: a part can be made to give every unit the one key, so that the comparison is what tells units apart.

/// Whether every key of a part is the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Collide(pub(crate) bool);

/// The key of a unit: 0 when every key of the part is the same, and `hash` otherwise.
pub(crate) fn key(collide: Collide, hash: u64) -> u64 {
    if collide.0 { 0 } else { hash }
}
