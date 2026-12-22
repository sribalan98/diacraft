//! Why a package's `mimetype` is not what R2 asks of it.

/// Why a package's `mimetype` is not what R2 asks of it. A package with any of these is read, with one [`Warning::MimetypeIrregular`](crate::Warning::MimetypeIrregular).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MimetypeFault {
    /// There is no `mimetype` entry.
    Absent,
    /// It is not the archive's first entry (its local header is not at byte 0).
    NotFirst,
    /// It is deflated, not stored.
    Compressed,
    /// Its local header has an extra field, so its bytes are not at byte 38.
    ExtraField,
    /// It is longer than [`MAX_MIMETYPE_BYTES`](crate::limits::MAX_MIMETYPE_BYTES), or not printable ASCII: it is not read as a media type.
    Unreadable,
    /// It names another media type than the manifest's root row, which wins.
    DisagreesWithManifest,
}

impl MimetypeFault {
    /// A word for the fault.
    pub fn word(self) -> &'static str {
        match self {
            MimetypeFault::Absent => "absent",
            MimetypeFault::NotFirst => "not_first",
            MimetypeFault::Compressed => "compressed",
            MimetypeFault::ExtraField => "extra_field",
            MimetypeFault::Unreadable => "unreadable",
            MimetypeFault::DisagreesWithManifest => "disagrees_with_manifest",
        }
    }
}
