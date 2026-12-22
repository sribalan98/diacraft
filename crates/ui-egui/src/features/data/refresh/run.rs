//! A refresh asked for that waits for a yes to some files.

use diacraft_engine::file_access::ScopeHandle;

/// A refresh asked for that waits for a yes to some files.
pub(super) struct Run {
    /// Every data set of it, in the order to refresh them.
    pub(super) sets: Vec<u32>,
    /// The data sets whose files are not trusted yet, with the file; the first is the one asked about.
    pub(super) asking: Vec<(u32, String)>,
    /// The data sets the person said yes to, each with the file it was asked about.
    pub(super) yes: Vec<(u32, String)>,
    pub(super) declined: Vec<u32>,
    /// The automation roots in force when it was asked for: a question a request raised is answered under them, whoever answers it.
    pub(super) scope: ScopeHandle,
}
