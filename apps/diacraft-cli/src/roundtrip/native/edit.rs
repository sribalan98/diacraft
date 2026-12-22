//! The edit a run makes before the trip.

use crate::args::{EditKind, RoundtripArgs};

/// The edit a run makes before the trip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Edit {
    /// A salted edit of the plan's table.
    Kind(EditKind),
    /// `--move DX,DY`: the move edit with a delta of the caller's own.
    Shift(f64, f64),
}

impl Edit {
    pub(super) fn of(args: &RoundtripArgs) -> Option<Edit> {
        match (args.edit, args.shift) {
            (Some(kind), _) => Some(Edit::Kind(kind)),
            (None, Some((dx, dy))) => Some(Edit::Shift(dx, dy)),
            (None, None) => None,
        }
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Edit::Kind(kind) => kind.word(),
            Edit::Shift(..) => EditKind::Move.word(),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/apps/diacraft-cli/src/roundtrip/native/edit/tests.rs"]
mod tests;
