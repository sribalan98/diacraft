//! Where each shape of a tree of shapes is, kept as a table of parents and places, and the walk from a shape up to the top level.

use crate::parts::shape::MAX_SHAPE_DEPTH;

/// Where one shape of a tree is: the entry of the shape it is in and its place in that shape's list. A table of these holds a tree whose memory does not grow with its depth: a
/// parent's entry comes before the entries of the shapes in it.
#[derive(Clone, Copy, Debug)]
pub struct PathEntry {
    /// The entry of the shape this one is in; [`PathEntry::NO_PARENT`] for a shape of the top level.
    pub parent: u32,
    /// The place of the shape in that shape's list, or in the top one.
    pub at: u32,
}

impl PathEntry {
    /// No parent: the entry is a top-level shape.
    pub const NO_PARENT: u32 = u32::MAX;

    /// The path to the shape of entry `at` of `entries`: the place of each shape from the top level down. `None` for an entry that is not one, and for a walk past
    /// [`MAX_SHAPE_DEPTH`] levels, which only a table the model did not build has.
    pub fn path_to(entries: &[PathEntry], at: u32) -> Option<Vec<u32>> {
        let mut entry = at;
        let mut path = Vec::new();
        loop {
            let found = entries.get(usize::try_from(entry).ok()?)?;
            path.push(found.at);
            if found.parent == PathEntry::NO_PARENT {
                break;
            }
            // Parents are earlier entries, so the walk up ends; the depth bound is for a table the model did not build.
            if path.len() > MAX_SHAPE_DEPTH {
                return None;
            }
            entry = found.parent;
        }
        path.reverse();
        Some(path)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/sheet/resolve/path_entry/tests.rs"]
mod tests;
