//! One row of the central directory: what a [`Judge`](crate::zip::Judge) is shown, and, for a row it keeps, what the [`Archive`](crate::zip::Archive) holds.

use crate::zip::dir as zipdir;

use super::Method;

/// One row of the central directory: what a [`Judge`](crate::zip::Judge) is shown, and, for a row it keeps, what the [`Archive`](crate::zip::Archive) holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The name. As the row gives it (a Unicode path field's when the field counts, else the name as written, UTF-8 or code page 437)
    /// to the judge; in the archive, the name the judge kept the entry under.
    pub name: String,
    /// The name as written, when a Unicode path field gave `name`, so that the judge can hold it to its rules too: a reader that ignores
    /// the field sees it. Given to the judge and not kept: `None` in the archive's entries.
    pub written: Option<String>,
    /// The name as written ends in a slash: a folder, which has no data (a folder whose row states a size is `zip_corrupt`).
    pub folder: bool,
    /// The general purpose bit flags of the row.
    pub flags: u16,
    /// The method number of the row. A file the archive keeps has 0 or 8 ([`Entry::compression`]); a folder may have any.
    pub method: u16,
    /// The CRC-32 the row states.
    pub crc: u32,
    /// The compressed size the row states (the ZIP64 field's when the row says so).
    pub compressed: u64,
    /// The uncompressed size the row states.
    pub size: u64,
    /// Where the entry's local header is, from byte 0.
    pub local_offset: usize,
    /// Where the entry's data starts, from byte 0: after its local header's name and extra field. 0 until the layout is read, so 0 for
    /// the judge.
    pub data_offset: usize,
    /// The length of the local header's extra field. 0 until the layout is read.
    pub local_extra_len: usize,
    /// The most bytes the entry may inflate to, as the judge said. 0 for the judge, and for a folder.
    pub cap: u64,
    /// Whether the entry counts toward the part limit and the package total, as the judge said. `false` for the judge, and for a folder.
    pub counted: bool,
    /// The row's "version made by" (APPNOTE 4.4.2): the system and the version of the writer.
    pub version_made_by: u16,
    /// The row's "version needed to extract" (APPNOTE 4.4.3).
    pub version_needed: u16,
    /// The row's MS-DOS time and date (APPNOTE 4.4.6), which a copy keeps and nothing else reads.
    pub time: u16,
    pub date: u16,
    /// The row's internal and external file attributes (APPNOTE 4.4.14, 4.4.15): the system's own bits, kept by a copy.
    pub internal_attributes: u16,
    pub external_attributes: u32,
    /// Where the entry's row of the central directory is, from byte 0, and how many bytes it takes (its fixed part, name, extra field
    /// and comment): what [`ArchiveWriter::copy`](crate::zip::ArchiveWriter::copy) writes again with only the offset changed.
    pub row_offset: usize,
    pub row_len: usize,
}

impl Entry {
    /// The name as written: [`Entry::written`] when a Unicode path field gave the name, else [`Entry::name`].
    pub fn written_name(&self) -> &str {
        self.written.as_deref().unwrap_or(&self.name)
    }

    /// The method, when it is one a package may use.
    pub fn compression(&self) -> Option<Method> {
        Method::from_number(self.method)
    }

    /// Stored, with no extra field in its local header: what asks of an ODF package's `mimetype`, whose name must
    /// then start at byte 30 and its bytes right after it. Whether it is the first entry is [`Entry::local_offset`] 0.
    pub fn is_plain_stored(&self) -> bool {
        self.compression() == Some(Method::Stored) && self.local_extra_len == 0
    }

    /// The extra field and the comment of the entry's central row, as written, read again from `bytes`, the file the entry was read from
    /// (for a comparison of two archives' headers). `None` when `bytes` hold no row there.
    pub fn row_extra_and_comment<'b>(&self, bytes: &'b [u8]) -> Option<(&'b [u8], &'b [u8])> {
        zipdir::row_fields(bytes, self.row_offset, self.row_len).ok().map(|row| (row.extra, row.comment))
    }

    /// The extra field of the entry's local header, as written, from `bytes`, the file the entry was read from. `None` when `bytes` do not
    /// reach it.
    pub fn local_extra<'b>(&self, bytes: &'b [u8]) -> Option<&'b [u8]> {
        bytes.get(self.data_offset.checked_sub(self.local_extra_len)?..self.data_offset)
    }
}
