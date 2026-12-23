//! The first shape with each `ID` in a tree of shapes (in document order), kept as each shape's parent and place, and not as a path for each: a path is up to `MAX_SHAPE_DEPTH` numbers, and a million shapes 200 levels deep would make the maps 858 MB.

use super::PathEntry;
use std::collections::HashMap;

/// The first shape with each `ID` in a tree of shapes (in document order), kept as each shape's parent and place, and not as a path for
/// each: a path is up to `MAX_SHAPE_DEPTH` numbers, and a million shapes 200 levels deep would make the maps 858 MB. A path is built, from
/// the entry of the shape, when one is asked for.
#[derive(Default)]
pub(super) struct ShapePaths {
    pub(super) entries: Vec<PathEntry>,
    pub(super) by_id: HashMap<u32, u32>,
}

impl ShapePaths {
    /// The path to the first shape with `id`: the place of each shape from the top level down.
    pub(super) fn path(&self, id: u32) -> Option<Vec<u32>> {
        PathEntry::path_to(&self.entries, *self.by_id.get(&id)?)
    }

    /// The numbers held, for [`ResolverStats::path_slots`](crate::sheet::resolve::ResolverStats::path_slots): two for each entry and one for each `ID`.
    pub(super) fn slots(&self) -> u64 {
        (self.entries.len() as u64).saturating_mul(2).saturating_add(self.by_id.len() as u64)
    }
}
