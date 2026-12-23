//! The collision hook as shipped: no unit of a part is made to have another's key.

/// Whether every key of a part is the same. Nothing collides in a build that ships.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Collide(());

/// The key of a unit: `hash` itself.
pub(crate) fn key(collide: Collide, hash: u64) -> u64 {
    let Collide(()) = collide;
    hash
}
