//! Bytes of an archive that a copy of its entries does not write, by why.

/// Bytes of an archive that a copy of its entries does not write, by why. Each is a count of bytes of the file read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dropped {
    /// `unannounced`: bytes no header announces, before the first entry, between two entries, after the last before the directory, and
    /// between the directory and the end records: what follows an entry that is not its local header, name, extra field, data, or the data
    /// descriptor its flags announce in the form its local header announces (a descriptor written where no flag says one follows is such
    /// bytes).
    pub unannounced: u64,
    /// `descriptor_form`: a data descriptor of another form than its entry's local header announces (APPNOTE 4.3.9.2: sizes of 8 bytes when
    /// the local header holds a ZIP64 record, of 4 when it does not), where bit 3 announces one and the announced form is not there, and the
    /// descriptor of the other form is, stating the row's checksum and sizes.
    pub descriptor_form: u64,
    /// `directory_tail`: bytes of the directory after its last row, which the reader leaves unread (a digital signature record, APPNOTE
    /// 4.3.13, or anything that is not a row).
    pub directory_tail: u64,
    /// `zip64_end_records`: the ZIP64 end record and its locator, from the record to the plain end record; the copy's plain end record
    /// counts what they counted.
    pub zip64_end_records: u64,
    /// `archive_comment`: the end record's comment.
    pub archive_comment: u64,
    /// `after_end_record`: bytes after the end record and its comment.
    pub after_end_record: u64,
}

impl Dropped {
    /// Every byte left out.
    pub fn total(&self) -> u64 {
        self.reasons().iter().fold(0u64, |sum, (_, bytes)| sum.saturating_add(*bytes))
    }

    /// Each reason's word and its count of bytes, in a fixed order, zeros included.
    pub fn reasons(&self) -> [(&'static str, u64); 6] {
        [
            ("unannounced", self.unannounced),
            ("descriptor_form", self.descriptor_form),
            ("directory_tail", self.directory_tail),
            ("zip64_end_records", self.zip64_end_records),
            ("archive_comment", self.archive_comment),
            ("after_end_record", self.after_end_record),
        ]
    }
}
