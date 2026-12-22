//! [`ShapeWalk`]: a depth-first walk of a shape tree with a stack of its own, so that no depth is too deep for it.

use std::sync::Arc;

use crate::parts::shape::{Shape, ShapeList};
use crate::sheet::shared_vec::Iter;

/// The shapes of a list and of its groups, each with its depth (0 for a shape of the list itself). Made by [`ShapeList::walk`].
///
/// The order is document order: a shape, then its members, then the next shape of its list. [`ShapeWalk::list_by_list`] changes it,
/// and [`ShapeWalk::to_depth`] bounds it. The walk does not recurse.
#[derive(Clone, Debug)]
pub struct ShapeWalk<'a> {
    /// The lists that are not finished, the one being read last, each with the depth of its shapes.
    stack: Vec<(Iter<'a, Arc<Shape>>, usize)>,
    /// How many levels of shapes are visited.
    levels: usize,
    list_by_list: bool,
}

impl ShapeWalk<'_> {
    /// Gives a whole list before any member of its shapes, then the member lists of its shapes, the last shape's first, each in the same way.
    #[must_use]
    pub fn list_by_list(mut self) -> Self {
        self.list_by_list = true;
        self
    }

    /// Visits `levels` levels of shapes and no more: the list's own shapes are the first level.
    #[must_use]
    pub fn to_depth(mut self, levels: usize) -> Self {
        self.levels = levels;
        if levels == 0 {
            self.stack.clear();
        }
        self
    }
}

impl ShapeList {
    /// Every shape of this list and of its groups, without recursion: see [`ShapeWalk`].
    pub fn walk(&self) -> ShapeWalk<'_> {
        ShapeWalk { stack: vec![(self.iter(), 0)], levels: usize::MAX, list_by_list: false }
    }
}

impl<'a> Iterator for ShapeWalk<'a> {
    type Item = (&'a Arc<Shape>, usize);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let (shapes, depth) = self.stack.last_mut()?;
            let depth = *depth;
            let Some(shape) = shapes.next() else {
                self.stack.pop();
                continue;
            };
            let below = depth.saturating_add(1);
            if !shape.children.is_empty() && below < self.levels {
                // On top, the members are read at once: document order. Under the list being read, they wait until it is finished.
                let at = if self.list_by_list { self.stack.len().saturating_sub(1) } else { self.stack.len() };
                self.stack.insert(at, (shape.children.iter(), below));
            }
            return Some((shape, depth));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/parts/shape/walk/tests.rs"]
mod tests;
