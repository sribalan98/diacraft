//! A package opened for a save to splice an edit into it: the archive, with nothing inflated but the manifest and `mimetype`, and what the package says of itself.

use super::Manifest;
use crate::package::ALWAYS_READ;
use crate::package::MANIFEST_PATH;
use crate::package::MIMETYPE_PATH;
use diacraft_container::zip::Archive;

/// A package opened for a save to splice an edit into it: the archive, with nothing inflated but the manifest and `mimetype`, and what the
/// package says of itself. The writer inflates the parts it changes and copies every other entry as it is.
pub(crate) struct Opened<'a> {
    pub archive: Archive<'a>,
    pub manifest: Manifest,
    /// The manifest's bytes and where its entry is in the archive.
    pub manifest_bytes: Vec<u8>,
    pub manifest_at: usize,
    /// What the package says it is, and whether its `mimetype` is as R2 asks.
    pub media_type: Option<String>,
    pub mimetype_regular: bool,
    /// The package holds a signature file.
    pub signed: bool,
}

impl Opened<'_> {
    /// The bytes a read of this package inflates beside the manifest, `mimetype` and the parts it always reads, at the sizes the directory states: every picture the drawing names, **whatever the
    /// media budget** (the read inflates them before it looks at that budget), and every other file, which it keeps. A save that holds such a read to a share of its memory refuses it here, before
    /// anything of it is inflated.
    pub(crate) fn media_inflated(&self) -> u64 {
        self.archive
            .entries()
            .iter()
            .filter(|e| !e.folder && e.name != MANIFEST_PATH && e.name != MIMETYPE_PATH && !ALWAYS_READ.contains(&e.name.as_str()))
            .fold(0, |sum, e| sum.saturating_add(e.size))
    }
}
