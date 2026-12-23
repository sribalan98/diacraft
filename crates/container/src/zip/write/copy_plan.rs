//! How one entry of an archive is copied: its row and its local header as written, where its data ends, the data descriptor its local header announces when that is there in the form announced, and whether the headers are kept byte for byte.

use crate::zip::dir as zipdir;

/// How one entry of an archive is copied: its row and its local header as written, where its data ends, the data descriptor its local
/// header announces when that is there in the form announced, and whether the headers are kept byte for byte. [`ArchiveWriter::copy`]
/// follows it and [`copy_account`] counts it, so the two cannot tell different stories.
pub(super) struct CopyPlan<'a> {
    pub(super) row: zipdir::RowFields<'a>,
    pub(super) local: zipdir::LocalFields<'a>,
    pub(super) data_end: usize,
    /// The length of the data descriptor after the data: 0 when the local header announces none, or the one it announces is not there.
    pub(super) descriptor: usize,
    /// The length of a data descriptor of the other form than the local header announces, at the end of the data, when bit 3 announces one and
    /// the announced form is not there: bytes the copy leaves out, counted as `descriptor_form`.
    pub(super) wrong_form: usize,
    pub(super) exact: bool,
}

impl CopyPlan<'_> {
    /// Where the entry's bytes end in the file: after its data, and after the data descriptor its local header announces when that is
    /// there. At most the next local header, or the directory (see [`plan`]).
    pub(super) fn end(&self) -> usize {
        self.data_end.saturating_add(self.descriptor)
    }

    /// Where what the copy accounts for ends: [`CopyPlan::end`], or the end of a descriptor of the wrong form, which the account counts under
    /// a reason of its own.
    pub(super) fn accounted_end(&self) -> usize {
        self.end().max(self.data_end.saturating_add(self.wrong_form))
    }
}
