//! What a scene reads at most (the numbers above; a test gives smaller ones to see each cap met).

use super::MAX_SCENE_SHAPES;

/// The most one-dimensional top-level shapes the scene looks at, in page order: a number the design did not give, ten times the connectors an edit routes ([`crate::draw::MAX_ROUTED_PER_EDIT`]), so that the
/// table of them is bounded whatever a file holds. A connector past it has no wire; the cut is kept in `Cut` and shown to nobody yet.
pub(crate) const MAX_SCENE_LINES: usize = 100_000;
/// The most rows of routes the scene reads for the legs of the page's connectors, counted over each connector and its master before any is merged (the jump pass's
/// [`crate::draw::MAX_JUMP_ROWS`]). A page past it is routed with the wires read, in page order.
pub(crate) const MAX_SCENE_ROUTE_ROWS: usize = 400_000;
/// The most rows one connector's route may have to be read: a connector with more is no route a person or DiaCraft draws, has no wire; the cut is kept in `Cut` and shown to nobody yet.
pub(crate) const MAX_SCENE_ROWS_EACH: usize = 4_096;
/// The most `Connect` rows the scene passes over to find the glue of the page's connectors: a number the design did not give, so that the table of glue is bounded whatever a file holds.
pub(crate) const MAX_SCENE_CONNECT_ROWS: usize = 400_000;

/// What a scene reads at most (the numbers above; a test gives smaller ones to see each cap met).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Caps {
    /// False for a scene that only supplies obstacles.
    pub read_wires: bool,
    pub shapes: usize,
    pub lines: usize,
    pub route_rows: usize,
    pub rows_each: usize,
    pub connect_rows: usize,
}

impl Default for Caps {
    fn default() -> Caps {
        Caps {
            read_wires: true,
            shapes: MAX_SCENE_SHAPES,
            lines: MAX_SCENE_LINES,
            route_rows: MAX_SCENE_ROUTE_ROWS,
            rows_each: MAX_SCENE_ROWS_EACH,
            connect_rows: MAX_SCENE_CONNECT_ROWS,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/route_scene/caps/tests.rs"]
mod tests;
