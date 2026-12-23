//! The elements of a [`SharedVec`], front to back or back to front.

use super::SharedVec;

/// The elements of a [`SharedVec`], front to back or back to front.
#[derive(Debug, Clone)]
pub struct Iter<'a, T> {
    pub(super) list: &'a SharedVec<T>,
    pub(super) front: usize,
    pub(super) back: usize,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.front >= self.back {
            return None;
        }
        let item = self.list.get(self.front);
        self.front += 1;
        item
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.back.saturating_sub(self.front);
        (left, Some(left))
    }
}

impl<T> DoubleEndedIterator for Iter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front >= self.back {
            return None;
        }
        self.back -= 1;
        self.list.get(self.back)
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}
