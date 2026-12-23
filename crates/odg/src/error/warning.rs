//! A thing found while reading that is not an error.

use super::MimetypeFault;
use std::fmt;

use super::shown_escaped;

/// A thing found while reading that is not an error. The package is read whole all the same, and the reader says what it saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    /// Bytes after the archive's end record and its comment, ignored (the container's R31 rule): how many. Class `bytes_after_end_record`
    /// (this crate's).
    BytesAfterEndRecord { count: usize },
    /// `mimetype` is not what R2 asks: each fault found, in the order of [`MimetypeFault`]. Class `mimetype_irregular`. One warning,
    /// whatever the number of faults.
    MimetypeIrregular { faults: Vec<MimetypeFault> },
    /// A file of the package the manifest does not list: `mimetype` and files under `META-INF/` need no row. Class
    /// `manifest_incomplete`. The first [`Limits::max_report_entries`](crate::Limits) are named, and the rest counted in
    /// [`Warning::MoreManifestIncomplete`].
    ManifestIncomplete { name: String },
    /// More files the manifest does not list than are named one by one. Class `manifest_incomplete`.
    MoreManifestIncomplete { count: usize },
    /// A manifest row for a file, or for a folder, that the package does not have. Class `manifest_lists_missing_file`. Named and
    /// counted as [`Warning::ManifestIncomplete`] is.
    ManifestListsMissingFile { path: String },
    /// More rows for missing files than are named one by one. Class `manifest_lists_missing_file`.
    MoreManifestListsMissingFile { count: usize },
    /// Two manifest rows with one `manifest:full-path`: the first is used. Class `manifest_duplicate_entry` (this crate's; R8 says each
    /// file is listed once).
    ManifestDuplicateEntry { path: String },
    /// More rows listed twice than are named one by one: how many. Class `manifest_duplicate_entry`.
    MoreManifestDuplicateEntries { count: usize },
    /// Manifest rows with no `manifest:full-path` (in the manifest's namespace): skipped, and how many. Class `manifest_entry_incomplete`
    /// (this crate's; R9 requires the attribute).
    ManifestEntryIncomplete { count: usize },
    /// The manifest has no root row (`/`) though `mimetype` exists, which R8 requires. Class `manifest_no_root_entry` (this crate's).
    ManifestNoRootEntry,
    /// Neither the manifest's root row nor `mimetype` says what the package is: it is read, and what its content says decides. Class
    /// `media_type_unknown` (this crate's).
    MediaTypeUnknown,
    /// A part whose tree a read keeps (`content.xml`, `styles.xml`) did not parse, so it was not looked through for macros. Its bytes are
    /// kept all the same, and `class` says what the parser found; the drawing's reader refuses it. Class `part_not_scanned` (this crate's).
    PartNotScanned { part: String, class: &'static str },
}

impl Warning {
    /// The class word.
    pub fn class(&self) -> &'static str {
        match self {
            Warning::BytesAfterEndRecord { .. } => "bytes_after_end_record",
            Warning::MimetypeIrregular { .. } => "mimetype_irregular",
            Warning::ManifestIncomplete { .. } | Warning::MoreManifestIncomplete { .. } => "manifest_incomplete",
            Warning::ManifestListsMissingFile { .. } | Warning::MoreManifestListsMissingFile { .. } => "manifest_lists_missing_file",
            Warning::ManifestDuplicateEntry { .. } | Warning::MoreManifestDuplicateEntries { .. } => "manifest_duplicate_entry",
            Warning::ManifestEntryIncomplete { .. } => "manifest_entry_incomplete",
            Warning::ManifestNoRootEntry => "manifest_no_root_entry",
            Warning::MediaTypeUnknown => "media_type_unknown",
            Warning::PartNotScanned { .. } => "part_not_scanned",
        }
    }
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Warning::BytesAfterEndRecord { count } => write!(f, "{count} bytes after the end record of the archive were ignored"),
            Warning::MimetypeIrregular { faults } => {
                let words: Vec<&str> = faults.iter().map(|fault| fault.word()).collect();
                write!(f, "the package's mimetype entry is not first, stored and plain as it should be ({})", words.join(", "))
            }
            Warning::ManifestIncomplete { name } => write!(f, "the manifest does not list \"{}\"", shown_escaped(name).escape_debug()),
            Warning::MoreManifestIncomplete { count } => write!(f, "the manifest does not list {count} more files"),
            Warning::ManifestListsMissingFile { path } => {
                write!(f, "the manifest lists \"{}\", which the package does not have", shown_escaped(path).escape_debug())
            }
            Warning::MoreManifestListsMissingFile { count } => write!(f, "the manifest lists {count} more files the package does not have"),
            Warning::ManifestDuplicateEntry { path } => {
                write!(f, "the manifest lists \"{}\" twice: the first row is used", shown_escaped(path).escape_debug())
            }
            Warning::MoreManifestDuplicateEntries { count } => write!(f, "the manifest lists {count} more files twice"),
            Warning::ManifestEntryIncomplete { count } => write!(f, "{count} rows of the manifest name no file and were skipped"),
            Warning::ManifestNoRootEntry => write!(f, "the manifest has no row for the package itself"),
            Warning::MediaTypeUnknown => write!(f, "the package does not say what kind of document it is"),
            Warning::PartNotScanned { part, class } => {
                write!(f, "\"{}\" was not looked through for macros: {class}", shown_escaped(part).escape_debug())
            }
        }
    }
}
