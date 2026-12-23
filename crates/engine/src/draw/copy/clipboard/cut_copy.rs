//! The copy a cut makes ([`cut_copy`](super::cut_copy())), with where its shapes are.

use super::Clipboard;
use super::Copied;

/// The copy a cut makes ([`cut_copy`](super::cut_copy())), with where its shapes are.
pub(crate) struct CutCopy(pub(super) Copied);

impl CutCopy {
    /// How many shapes are on the clipboard, not counting their members.
    pub(crate) fn len(&self) -> usize {
        self.0.clipboard.len()
    }

    pub(crate) fn into_clipboard(self) -> Clipboard {
        self.0.clipboard
    }
}
