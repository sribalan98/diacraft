//! The rows, in order.

use crate::ContainerError;
use crate::work::Work;

use super::{
    EXTRA_UNICODE_PATH, EXTRA_ZIP64, Fields, Plan, ROW_FIXED_LEN, ROW_SIGNATURE, SENTINEL16, SENTINEL32, corrupt, cp437, extra_record, offset,
};

/// A central directory file header must not exceed this many bytes, name, extra field and comment included.
const MAX_ROW_BYTES: usize = 65_535;

/// General purpose flag bit 11: the name is UTF-8.
pub(crate) const FLAG_UTF8_NAME: u16 = 0x0800;

/// One row of the directory, as much of it as is kept.
pub(crate) struct Row {
    /// The name: the Unicode path field's when the field counts, else the name as written, decoded (UTF-8, or code page 437).
    pub name: String,
    /// The name as written, decoded, when a Unicode path field gave `name`; `None` when `name` is the name as written.
    pub written: Option<String>,
    /// The name *as written* ends in a slash: the entry is a folder, whatever a Unicode path field says.
    pub folder: bool,
    pub flags: u16,
    pub method: u16,
    pub crc: u32,
    pub compressed: u64,
    pub declared: u64,
    /// Offset of the entry's local header, from byte 0.
    pub local_offset: usize,
    /// The row's "version made by" and "version needed to extract" (APPNOTE 4.4.2, 4.4.3).
    pub made_by: u16,
    pub needed: u16,
    /// The MS-DOS time and date of the row.
    pub time: u16,
    pub date: u16,
    /// The internal and external file attributes (APPNOTE 4.4.14, 4.4.15).
    pub internal: u16,
    pub external: u32,
    /// Where the row is, from byte 0, and how many bytes it takes (its fixed part, name, extra field and comment).
    pub row_offset: usize,
    pub row_len: usize,
}

/// The rows, in order. Each call reads one row, and the walk ends after exactly `count` of them or at the first error.
///
/// * **Rows are walked once, in order**, never past the directory, never more than the count. A row of more than 65,535 bytes is
///   `zip_corrupt`. Nothing of a row is stored but what the caller asks for: the name as written (refused before it is copied if it
///   is more than three times the name limit), the name a Unicode path field gives, and numbers. The field's name is copied as the row
///   holds it, at most what is left of the row's 65,535 bytes, before any judge sees it: its length is the judge's to refuse (the opc
///   judge does, after its rules for the name as written), and the copy is dropped with the row. Extra fields are read for the ZIP64
///   sizes and offset and for the Unicode path, and dropped; of each of those two fields the first in a row counts.
/// * **The name as written is given with the name a Unicode path field gives.** A row whose field counts (version 1, with the checksum of
///   the name as written) has the field's name, and its name as written beside it (`Row::written`), so that the caller's judge can hold
///   the name as written to the same rules: any reader that does not read the field sees that name, and a field must not make a hostile
///   name into a harmless one. Whether the entry is a folder is said by the name as written alone.
/// * **The walk has to use the directory up**: see `Rows::finish`.
pub(crate) struct Rows<'a, 'w> {
    directory: &'a [u8],
    at: usize,
    left: u64,
    name_cap: usize,
    work: &'w mut Work,
}

/// The name of a row, and the name as written when a Unicode path field replaced it.
struct Name {
    text: String,
    written: Option<String>,
    folder: bool,
}

impl<'a, 'w> Rows<'a, 'w> {
    /// `name_cap` is the name limit in bytes: a name more than three times as long as written is refused before it is copied (a
    /// name may be shorter once its percent-escapes are decoded, and longer once code page 437 is, by up to three times).
    pub(crate) fn new(bytes: &'a [u8], plan: &Plan, name_cap: usize, work: &'w mut Work) -> Self {
        Rows { directory: bytes.get(..plan.end).unwrap_or_default(), at: plan.start, left: plan.count, name_cap, work }
    }

    fn row(&mut self) -> Result<Row, ContainerError> {
        self.work.rows = self.work.rows.saturating_add(1);
        let row_offset = self.at;
        let mut f = Fields::new(self.directory, self.at);
        if f.take(ROW_SIGNATURE.len())? != ROW_SIGNATURE {
            return Err(corrupt("there is no central directory row where the end record says there is one"));
        }
        let (made_by, needed) = (f.u16()?, f.u16()?);
        let flags = f.u16()?;
        let method = f.u16()?;
        let (time, date) = (f.u16()?, f.u16()?);
        let crc = f.u32()?;
        let (compressed32, declared32) = (f.u32()?, f.u32()?);
        let (name_len, extra_len, comment_len) = (usize::from(f.u16()?), usize::from(f.u16()?), usize::from(f.u16()?));
        let disk = f.u16()?;
        let (internal, external) = (f.u16()?, f.u32()?);
        let local32 = f.u32()?;
        if ROW_FIXED_LEN + name_len + extra_len + comment_len > MAX_ROW_BYTES {
            return Err(corrupt("a row of the directory is longer than 65,535 bytes"));
        }
        let raw_name = f.take(name_len)?;
        let extra = f.take(extra_len)?;
        f.take(comment_len)?;
        let too_long = |raw: &[u8]| ContainerError::InvalidPartName {
            name: String::from_utf8_lossy(raw.get(..64).unwrap_or(raw)).into_owned(),
            reason: "longer than the limit",
        };
        if name_len > self.name_cap.saturating_mul(3) {
            return Err(too_long(raw_name));
        }
        let (zip64, unicode) = extra_fields(extra, self.work);
        let mut zip64 = zip64.map(|body| Fields::new(body, 0));
        let mut wide = |value: u32| -> Result<u64, ContainerError> {
            if value != SENTINEL32 {
                return Ok(u64::from(value));
            }
            zip64
                .as_mut()
                .ok_or_else(|| corrupt("a row leaves a value to its ZIP64 field, and has none"))?
                .u64()
                .map_err(|_| corrupt("a ZIP64 field is too short for the values its row leaves to it"))
        };
        let declared = wide(declared32)?;
        let compressed = wide(compressed32)?;
        let local = wide(local32)?;
        if disk != 0 && !(disk == SENTINEL16 && zip64.as_mut().is_some_and(|z| z.u32().is_ok_and(|d| d == 0))) {
            return Err(corrupt("a row says its entry is on another disk"));
        }
        let name = decode_name(raw_name, flags, unicode, self.work)?;
        self.at = f.at;
        Ok(Row {
            name: name.text,
            written: name.written,
            folder: name.folder,
            flags,
            method,
            crc,
            compressed,
            declared,
            local_offset: offset(local, "the offset of a local header")?,
            made_by,
            needed,
            time,
            date,
            internal,
            external,
            row_offset,
            row_len: f.at.saturating_sub(row_offset),
        })
    }
}

impl Rows<'_, '_> {
    /// After the last row the count allows: what is left of the directory must not be another row. A count below the rows the directory
    /// holds (one flipped bit, a count that wrapped past 65,535) would otherwise read as a package with parts gone, and a later save
    /// would lose them. What may follow the rows is what the format puts there or nothing at all: the digital signature record
    /// (`PK\x05\x05`) and bytes that are not a row are not read and not refused; four bytes that start a row are.
    pub(crate) fn finish(&self) -> Result<(), ContainerError> {
        let rest = self.directory.get(self.at..).unwrap_or_default();
        if rest.starts_with(ROW_SIGNATURE) {
            return Err(corrupt("the directory holds more rows than the end record counts"));
        }
        Ok(())
    }

    /// Where the walk is: after the last row read, once the count is met.
    pub(crate) fn position(&self) -> usize {
        self.at
    }
}

impl Iterator for Rows<'_, '_> {
    type Item = Result<Row, ContainerError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        let row = self.row();
        if row.is_err() {
            self.left = 0;
        }
        Some(row)
    }
}

/// The ZIP64 field's body and the Unicode path field's body, the first of each, from an extra field area. Nothing is kept: a record
/// that runs past the area, or bytes too few to be a record, end the scan. Each record walked is counted (`Work::extra_records`).
pub(super) fn extra_fields<'a>(extra: &'a [u8], work: &mut Work) -> (Option<&'a [u8]>, Option<&'a [u8]>) {
    let (mut zip64, mut unicode) = (None, None);
    let mut rest = extra;
    while let Ok((id, body, after)) = extra_record(rest) {
        work.extra_records = work.extra_records.saturating_add(1);
        match id {
            EXTRA_ZIP64 => zip64 = zip64.or(Some(body)),
            EXTRA_UNICODE_PATH => unicode = unicode.or(Some(body)),
            _ => {}
        }
        rest = after;
    }
    (zip64, unicode)
}

/// The name of a row. The Unicode path field (Info-ZIP's `up`) counts when it says it is for this name, by the checksum of the name as
/// written; then flag bit 11 says UTF-8; else the bytes are UTF-8 if they are, and code page 437 if they are not (the ZIP format's own
/// default). Whether the entry is a folder is the name as written's to say (it ends in a slash), whatever the field says: the caller's
/// judge holds the field to agree with it.
fn decode_name(raw: &[u8], flags: u16, unicode: Option<&[u8]>, work: &mut Work) -> Result<Name, ContainerError> {
    Work::add(&mut work.name_bytes, raw.len());
    let folder = raw.last() == Some(&b'/');
    let written = match std::str::from_utf8(raw) {
        Ok(text) => text.to_owned(),
        Err(_) if flags & FLAG_UTF8_NAME != 0 => return Err(corrupt("a name the row flags as UTF-8 is not")),
        Err(_) => raw.iter().map(|&b| cp437(b)).collect(),
    };
    if let Some(body) = unicode {
        let mut f = Fields::new(body, 0);
        if let (Ok(1), Ok(crc)) = (f.take(1).map(|v| v.first().copied().unwrap_or(0)), f.u32())
            && crc == crc32fast::hash(raw)
            && let Some(text) = body.get(f.at..).and_then(|b| std::str::from_utf8(b).ok())
        {
            Work::add(&mut work.name_bytes, text.len());
            return Ok(Name { text: text.to_owned(), written: Some(written), folder });
        }
    }
    Ok(Name { text: written, written: None, folder })
}
