//! Test-only readers of the look reader.

use super::Reader;

impl<'a, 'c> Reader<'a, 'c> {
    /// The answers kept now.
    pub(crate) fn answers_kept(&self) -> usize {
        self.themed.borrow().len()
    }
}
