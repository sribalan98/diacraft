//! What a page was made ready for: the kind of query, and the shapes that move (sorted, each once; they are never targets).

use diacraft_engine::snap::Kind;

/// What a page was made ready for: the kind of query, and the shapes that move (sorted, each once; they are never targets).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warm {
    pub moving: Vec<u32>,
    pub kind: Kind,
}

impl Warm {
    pub fn new(moving: &[u32], kind: Kind) -> Warm {
        let mut moving = moving.to_vec();
        moving.sort_unstable();
        moving.dedup();
        Warm { moving, kind }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/snap_reader/warm/tests.rs"]
mod tests;
