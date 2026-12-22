//! Closes the work when it is dropped, whatever ends the read (it returns, or it unwinds), so that the threads of the scope can be joined.

use super::Ahead;

/// Closes the work when it is dropped, whatever ends the read (it returns, or it unwinds), so that the threads of the scope can be joined.
pub(crate) struct Closer<'a>(pub &'a Ahead);

impl Drop for Closer<'_> {
    fn drop(&mut self) {
        self.0.close();
    }
}
