//! Work tallies and a memory override of file input and output as shipped: nothing is counted and no override is set.

use diacraft_doc::Document;

/// Counts `n` faces looked at by a face table's lookup.
pub(crate) fn face_probed(_n: usize) {}

/// Counts `n` colours looked at by a colour table's lookup.
pub(crate) fn colour_probed(_n: usize) {}

/// Counts `n` rows looked at by the pricing of a version of the drawing.
pub(crate) fn row_looked_at(_n: usize) {}

/// Counts a fill pattern master whose tile a save draws.
pub(crate) fn pattern_tile_drawn() {}

/// Counts a model that a save looks through for the parts its file holds as embeddings.
pub(crate) fn natively_looked_for() {}

/// Counts the room's model and scratch beside the versions alive during a draw.io finish.
pub(crate) fn room_finish_peaks(_snapshots: &[Document], _current: &Document, _model: u64, _scratch: u64) {}

/// The memory a save may hold when a test overrides it, as shipped: none.
pub(crate) fn memory_override() -> Option<u64> {
    None
}

/// The steps the copy of an `.odg` save may take when a test overrides them, as shipped: none.
pub(crate) fn steps_override() -> Option<u64> {
    None
}

/// The items the reader of the file of an `.odg` save may take when a test overrides them, as shipped: none.
pub(crate) fn items_override() -> Option<usize> {
    None
}

/// The address space a save of a VSDX file is held to when a test overrides it, as shipped: none.
pub(crate) fn space_override() -> Option<u64> {
    None
}
