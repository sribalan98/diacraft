//! Faults a test asks for, as shipped: none.

/// What a worker does as it starts: nothing.
#[derive(Clone, Default)]
pub(crate) struct Hold(());

/// Which reservations of the writer's sink the tests refuse: none in a build that ships.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Refuse(());

/// Does nothing as a worker starts at `place`.
pub(crate) fn hold(_hold: &Hold, _place: usize) {}

/// Whether the reservation is refused: never in a build that ships.
pub(crate) fn refuses(_refuse: Refuse, _step: bool) -> bool {
    false
}

/// Panics if the entry `name` is one a test armed to panic: never in a build that ships.
pub(crate) fn strike_pack(_name: &str) {}
