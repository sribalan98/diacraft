//! Work tallies and a memory override of file input and output for tests.

use std::cell::Cell;

use diacraft_doc::Document;
use diacraft_sheetxml::model::held_bytes_of;

thread_local! {
    /// The faces of a table a lookup of a face has looked at in this thread.
    static FACES_PROBED: Cell<u64> = const { Cell::new(0) };
    /// The colours of a table a lookup of a colour has looked at in this thread.
    static COLOURS_PROBED: Cell<u64> = const { Cell::new(0) };
    /// The rows the pricing of this thread has looked at: priced, or passed over to mark the formulas a new version holds still.
    static ROWS_LOOKED_AT: Cell<u64> = const { Cell::new(0) };
    /// The fill pattern masters whose tiles this thread has drawn.
    static TILES_DRAWN: Cell<u64> = const { Cell::new(0) };
    /// The peaks of the draw.io finish in this thread, while a test measures it.
    static PEAKS: Cell<Option<Peaks>> = const { Cell::new(None) };
    /// The memory a save may hold in this thread, when a test overrides it.
    static MEMORY_OVERRIDE: Cell<Option<u64>> = const { Cell::new(None) };
}

/// Optional independent whole-model counts on the small import fixture. The production path uses changed chunks.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Peaks {
    pub values: u64,
    pub routing: u64,
    pub routing_scratch: u64,
}

/// Sets every count back to zero.
pub(crate) fn reset() {
    FACES_PROBED.with(|c| c.set(0));
    COLOURS_PROBED.with(|c| c.set(0));
    ROWS_LOOKED_AT.with(|c| c.set(0));
    TILES_DRAWN.with(|c| c.set(0));
}

/// Counts `n` faces looked at by a face table's lookup.
pub(crate) fn face_probed(n: usize) {
    FACES_PROBED.with(|c| c.set(c.get().saturating_add(u64::try_from(n).unwrap_or(u64::MAX))));
}

/// The faces looked at by the lookups of this thread.
pub(crate) fn faces_probed() -> u64 {
    FACES_PROBED.with(Cell::get)
}

/// Counts `n` colours looked at by a colour table's lookup.
pub(crate) fn colour_probed(n: usize) {
    COLOURS_PROBED.with(|c| c.set(c.get().saturating_add(u64::try_from(n).unwrap_or(u64::MAX))));
}

/// The colours looked at by the lookups of this thread.
pub(crate) fn colours_probed() -> u64 {
    COLOURS_PROBED.with(Cell::get)
}

/// Counts `n` rows looked at by the pricing of a version of the drawing.
pub(crate) fn row_looked_at(n: usize) {
    ROWS_LOOKED_AT.with(|c| c.set(c.get().saturating_add(u64::try_from(n).unwrap_or(u64::MAX))));
}

/// The rows the pricing of this thread has looked at.
pub(crate) fn rows_looked_at() -> u64 {
    ROWS_LOOKED_AT.with(Cell::get)
}

/// Counts a fill pattern master whose tile a save draws.
pub(crate) fn pattern_tile_drawn() {
    TILES_DRAWN.with(|c| c.set(c.get().saturating_add(1)));
}

/// The fill pattern masters whose tiles have been drawn in this thread.
pub(crate) fn tiles_drawn() -> u64 {
    TILES_DRAWN.with(Cell::get)
}

/// Starts measuring the peaks of a draw.io finish in this thread.
pub(crate) fn begin_room_peaks() {
    PEAKS.with(|c| c.set(Some(Peaks::default())));
}

/// Counts the room's model and scratch beside the versions alive during a draw.io finish.
pub(crate) fn room_finish_peaks(snapshots: &[Document], current: &Document, model: u64, scratch: u64) {
    PEAKS.with(|cell| {
        let Some(mut peaks) = cell.get() else { return };
        let exact = held_bytes_of(snapshots.iter().chain([current]), u64::MAX);
        assert!(model >= exact, "model estimate {model} below the distinct live allocations {exact}");
        if snapshots.is_empty() {
            peaks.values = peaks.values.max(exact + scratch);
        } else if exact + scratch > peaks.routing {
            peaks.routing = exact + scratch;
            peaks.routing_scratch = scratch;
        }
        cell.set(Some(peaks));
    });
}

/// Stops measuring the peaks of a draw.io finish in this thread and returns them.
pub(crate) fn take_room_peaks() -> Peaks {
    PEAKS.with(|cell| cell.replace(None)).unwrap_or_default()
}

/// The memory a save may hold in this thread, when a test overrides it.
pub(crate) fn memory_override() -> Option<u64> {
    MEMORY_OVERRIDE.with(Cell::get)
}

/// Overrides the memory a save may hold in this thread, or clears the override with `None`.
pub(crate) fn set_memory_override(less: Option<u64>) {
    MEMORY_OVERRIDE.with(|c| c.set(less));
}
