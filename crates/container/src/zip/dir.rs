//! The central directory of a ZIP archive: the end record, the ZIP64 records and the rows, read here from the public PKWARE APPNOTE and.
//!
//! No ZIP library is used, and none of its text is in this code: one that was tried spent minutes on a file of a megabyte whose tail was
//! end-record signatures, and 690 MB on a file of 64 MB of empty extra fields, before any limit applied. The rules here keep the
//! reader's cost a function of the file and nothing else: offsets from byte 0 and no guessed shift, one backward scan for the end record
//! (`find_end_record`), a count checked against the directory's bytes before a row is read (`locate`), and rows walked once, in order,
//! keeping nothing of a row but what the caller asks for (`Rows`).

mod fields;
mod rows;

use std::cmp::Ordering;

use crate::ContainerError;
use crate::work::Work;
use fields::Fields;
pub(crate) use rows::{FLAG_UTF8_NAME, Rows};

const ROW_SIGNATURE: &[u8] = b"PK\x01\x02";
const END_SIGNATURE: &[u8] = b"PK\x05\x06";
const LOCATOR_SIGNATURE: &[u8] = b"PK\x06\x07";
const END64_SIGNATURE: &[u8] = b"PK\x06\x06";
/// The signature of a local file header.
pub(crate) const LOCAL_SIGNATURE: &[u8] = b"PK\x03\x04";

const END_LEN: usize = 22;
const LOCATOR_LEN: usize = 20;
const END64_LEN: usize = 56;
/// The fixed part of a row of the directory: a row of fewer bytes cannot exist.
const ROW_FIXED_LEN: usize = 46;
const LOCAL_FIXED_LEN: usize = 30;
/// The longest comment an end record can have: the length is 16 bits.
const MAX_COMMENT: usize = 65_535;
/// The ZIP64 "look elsewhere" values.
const SENTINEL16: u16 = 0xFFFF;
const SENTINEL32: u32 = 0xFFFF_FFFF;
const EXTRA_ZIP64: u16 = 0x0001;
const EXTRA_UNICODE_PATH: u16 = 0x7075;

/// Where in a central row its local header's offset is written (APPNOTE 4.3.12): the one field a copy changes.
pub(crate) const ROW_OFFSET_FIELD: usize = 42;

/// The signature a data descriptor may start with (APPNOTE 4.3.9.3).
const DESCRIPTOR_SIGNATURE: u32 = 0x0807_4B50;

/// Where the directory is, and how many rows the end record says it has.
pub(crate) struct Plan {
    /// Rows the directory is said to hold (the ZIP64 count when the record says so).
    pub count: u64,
    /// Offset of the first row, from byte 0.
    pub start: usize,
    /// Offset just past the last byte the directory is said to have.
    pub end: usize,
    /// Bytes after the end record and its comment, which are ignored: 0 for a record that ends the file.
    pub after: usize,
    /// Where the plain end record is, from byte 0, and how many bytes of comment it has.
    pub(crate) end_record: usize,
    pub comment: usize,
    /// Where the ZIP64 end record is, when it was read: its bytes and its locator's run from here to the plain end record.
    pub(crate) zip64_record: Option<usize>,
}

/// The end record, and how many bytes follow it and its comment.
struct EndRecord {
    at: usize,
    after: usize,
}

/// What an entry's local header says of where its data is: the offset of the data (after the header's own name and extra field), and
/// the length of that extra field.
pub(crate) struct LocalHeader {
    pub data: usize,
    pub extra_len: usize,
}

/// Every field of a local header, as written: what a copy of an entry compares with its row before it keeps the header's bytes.
pub(crate) struct LocalFields<'a> {
    pub flags: u16,
    pub method: u16,
    pub crc: u32,
    pub compressed: u32,
    pub size: u32,
    pub name: &'a [u8],
    /// The local header's extra field, as written.
    pub extra: &'a [u8],
    /// Where the entry's data starts, from byte 0: after the header's name and extra field.
    pub data: usize,
}

/// The fields of a central row that a copy of its entry needs, as written: the row's own bytes, and what is checked before they are kept.
pub(crate) struct RowFields<'a> {
    /// The whole row: its fixed part, name, extra field and comment.
    pub bytes: &'a [u8],
    pub flags: u16,
    pub method: u16,
    pub crc: u32,
    pub(crate) compressed32: u32,
    pub size32: u32,
    pub disk: u16,
    pub(crate) local32: u32,
    /// The name as written.
    pub name: &'a [u8],
    /// The row's extra field and its comment, as written.
    pub extra: &'a [u8],
    pub comment: &'a [u8],
}

pub(crate) fn corrupt(detail: impl Into<String>) -> ContainerError {
    ContainerError::ZipCorrupt { detail: detail.into() }
}

fn cut() -> ContainerError {
    corrupt("a record of the archive is cut short")
}

fn offset(value: u64, what: &str) -> Result<usize, ContainerError> {
    usize::try_from(value).map_err(|_| corrupt(format!("{what} is past anything this machine can address")))
}

/// The end record, by one backward scan of the final 65,557 bytes: the last place where the signature stands and the
/// record's own comment length ends exactly at the end of the file; and if there is none, the last place where the signature stands and
/// the comment ends inside the file, with the bytes after it counted and ignored. A record whose comment runs past the end of the file
/// does not fit. The scan does not stop at a record that only fits, since one that ends the file may be before it and wins; and it makes no
/// second try, whatever the record says, so the cost is that of one pass over a window of a fixed size (`Work::end_scan` counts it).
///
/// A file in which no record fits is `not_zip`, or `zip_corrupt` if it starts with a local header. Bytes in a comment that look like an end
/// record do not count unless their own comment length reaches the end of the file: one that does *is* the end record, and decides, so a
/// file built to be two archives gets one reading, and this is which.
fn find_end_record(bytes: &[u8], work: &mut Work) -> Option<EndRecord> {
    let last = bytes.len().checked_sub(END_LEN)?;
    let first = last.saturating_sub(MAX_COMMENT);
    let mut fits: Option<EndRecord> = None;
    for at in (first..=last).rev() {
        work.end_scan = work.end_scan.saturating_add(1);
        if bytes.get(at..at + END_SIGNATURE.len()) != Some(END_SIGNATURE) {
            continue;
        }
        let Some(comment) = bytes.get(at + 20..at + 22).and_then(|c| <[u8; 2]>::try_from(c).ok()).map(u16::from_le_bytes) else { continue };
        match (at + END_LEN + usize::from(comment)).cmp(&bytes.len()) {
            Ordering::Equal => return Some(EndRecord { at, after: 0 }),
            Ordering::Less if fits.is_none() => fits = Some(EndRecord { at, after: bytes.len() - (at + END_LEN + usize::from(comment)) }),
            _ => {}
        }
    }
    fits
}

/// Finds the end record and, through it and the ZIP64 records, the directory. Nothing of the directory is read yet.
///
/// * **Offsets are from byte 0.** An archive with bytes in front of it (a stub, a prefix) has offsets that reach nothing, and is
///   `zip_corrupt` when the end record is found but its offsets do not reach their signatures. No shift is guessed.
/// * **An appended directory**: an archive with a second directory and end record appended reads as the second says, and the first
///   directory, and any entry only it names, are bytes that nobody reads: not parts, not an error, not a warning.
/// * **The ZIP64 record** is read when any field of the plain record is its "look elsewhere" value (0xFFFF or 0xFFFFFFFF), and then only
///   for the values the plain record leaves to it; one the plain record gives itself stands. When it is read, *its* disk fields decide
///   whether the archive is a single disk, and the plain record's disk numbers and the locator's disk fields are not read (labelled:
///   harmless, because every offset is from byte 0 and checked against the signature it must reach, so an archive that spans disks finds
///   no record where it says one is).
/// * **The count is checked against the bytes** before a row is read: a count whose rows, at 46 bytes at least, cannot fit in the size the
///   record gives the directory is `zip_corrupt`, so a flipped bit in a count is damage. A count that fits but is more than the limit is
///   `too_many_parts` (the reader's).
pub(crate) fn locate(bytes: &[u8], work: &mut Work) -> Result<Plan, ContainerError> {
    let Some(EndRecord { at, after }) = find_end_record(bytes, work) else {
        return Err(if bytes.starts_with(LOCAL_SIGNATURE) { corrupt("the archive has no end record") } else { ContainerError::NotZip });
    };
    let mut record = Fields::new(bytes, at + END_SIGNATURE.len());
    let (disk, directory_disk, on_disk, total) = (record.u16()?, record.u16()?, record.u16()?, record.u16()?);
    let (size, start) = (record.u32()?, record.u32()?);
    let comment = usize::from(record.u16()?);
    let (mut count, mut size, mut start) = (u64::from(total), u64::from(size), u64::from(start));
    let mut boundary = at;
    let mut zip64_record = None;
    let mut single_disk = disk == 0 && directory_disk == 0 && on_disk == total;
    let wants_zip64 = [disk, directory_disk, on_disk, total].contains(&SENTINEL16) || size == u64::from(SENTINEL32) || start == u64::from(SENTINEL32);
    let locator = at.checked_sub(LOCATOR_LEN).filter(|&from| bytes.get(from..from + LOCATOR_SIGNATURE.len()) == Some(LOCATOR_SIGNATURE));
    if let (true, Some(locator)) = (wants_zip64, locator) {
        let mut l = Fields::new(bytes, locator + LOCATOR_SIGNATURE.len());
        l.u32()?; // the disk of the ZIP64 record
        let record = offset(l.u64()?, "the offset of the ZIP64 end record")?;
        if record.checked_add(END64_LEN).is_none_or(|stop| stop > locator) {
            return Err(corrupt("the ZIP64 end record is not before its locator"));
        }
        if bytes.get(record..record + END64_SIGNATURE.len()) != Some(END64_SIGNATURE) {
            return Err(corrupt("there is no ZIP64 end record where its locator says"));
        }
        let mut z = Fields::new(bytes, record + END64_SIGNATURE.len());
        let remaining = z.u64()?;
        z.take(4)?; // the versions
        let (z_disk, z_directory_disk, z_on_disk, z_total, z_size, z_start) = (z.u32()?, z.u32()?, z.u64()?, z.u64()?, z.u64()?, z.u64()?);
        if remaining < 44 {
            return Err(corrupt("the ZIP64 end record is too short to be one"));
        }
        // A value the plain record gives as "look elsewhere" is read here; one it gives for itself stands.
        if total == SENTINEL16 {
            count = z_total;
        }
        if size == u64::from(SENTINEL32) {
            size = z_size;
        }
        if start == u64::from(SENTINEL32) {
            start = z_start;
        }
        single_disk = z_disk == 0 && z_directory_disk == 0 && z_on_disk == z_total;
        boundary = record;
        zip64_record = Some(record);
    }
    if !single_disk {
        return Err(corrupt("the archive is not a single-disk archive"));
    }
    let start = offset(start, "the offset of the directory")?;
    let end = start.checked_add(offset(size, "the size of the directory")?).filter(|&e| e <= boundary);
    let Some(end) = end else { return Err(corrupt("the directory does not end before the end record")) };
    // Before anything is read, a count has to fit: at 46 bytes at least a row.
    if u128::from(count) * ROW_FIXED_LEN as u128 > (end - start) as u128 {
        return Err(corrupt(format!("the end record counts {count} rows, which do not fit in the {} bytes it gives the directory", end - start)));
    }
    Ok(Plan { count, start, end, after, end_record: at, comment, zip64_record })
}

/// One record of an extra field area: its id, its body and what follows it.
fn extra_record(area: &[u8]) -> Result<(u16, &[u8], &[u8]), ContainerError> {
    let mut f = Fields::new(area, 0);
    let (id, size) = (f.u16()?, usize::from(f.u16()?));
    let body = f.take(size)?;
    Ok((id, body, area.get(f.at..).unwrap_or_default()))
}

/// A name as written, decoded as the reader decodes one with no Unicode path field: UTF-8 when the bytes are, else code page 437.
pub(crate) fn decode_written(raw: &[u8]) -> String {
    match std::str::from_utf8(raw) {
        Ok(text) => text.to_owned(),
        Err(_) => raw.iter().map(|&b| cp437(b)).collect(),
    }
}

/// Code page 437 for the bytes from 0x80 up (the ZIP format's name encoding when flag bit 11 is not set); below that, ASCII.
fn cp437(byte: u8) -> char {
    const HIGH: [char; 128] = [
        'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å', 'É', 'æ', 'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', '¢',
        '£', '¥', '₧', 'ƒ', 'á', 'í', 'ó', 'ú', 'ñ', 'Ñ', 'ª', 'º', '¿', '⌐', '¬', '½', '¼', '¡', '«', '»', '░', '▒', '▓', '│', '┤', '╡', '╢', '╖',
        '╕', '╣', '║', '╗', '╝', '╜', '╛', '┐', '└', '┴', '┬', '├', '─', '┼', '╞', '╟', '╚', '╔', '╩', '╦', '╠', '═', '╬', '╧', '╨', '╤', '╥', '╙',
        '╘', '╒', '╓', '╫', '╪', '┘', '┌', '█', '▄', '▌', '▐', '▀', 'α', 'ß', 'Γ', 'π', 'Σ', 'σ', 'µ', 'τ', 'Φ', 'Θ', 'Ω', 'δ', '∞', 'φ', 'ε', '∩',
        '≡', '±', '≥', '≤', '⌠', '⌡', '÷', '≈', '°', '∙', '·', '√', 'ⁿ', '²', '■', '\u{a0}',
    ];
    match byte.checked_sub(0x80).and_then(|i| HIGH.get(usize::from(i))) {
        Some(&c) => c,
        None => char::from(byte),
    }
}

/// The local header at `local_offset`, for the lengths of its own name and extra field, which say where the data starts. Nothing else of
/// the local header is read or believed (the central row decides the name, method, sizes and checksum: see `Archive` in `read.rs`).
pub(crate) fn local_header(bytes: &[u8], local_offset: usize, work: &mut Work) -> Result<LocalHeader, ContainerError> {
    work.local_headers = work.local_headers.saturating_add(1);
    let mut f = Fields::new(bytes, local_offset);
    if f.take(LOCAL_SIGNATURE.len())? != LOCAL_SIGNATURE {
        return Err(corrupt("there is no local header where the directory says there is one"));
    }
    f.take(LOCAL_FIXED_LEN - LOCAL_SIGNATURE.len() - 4)?; // versions, flags, method, time, date, checksum, sizes
    let (name_len, extra_len) = (usize::from(f.u16()?), usize::from(f.u16()?));
    let data = f.at.checked_add(name_len).and_then(|n| n.checked_add(extra_len)).ok_or_else(cut)?;
    Ok(LocalHeader { data, extra_len })
}

/// The local header at `local_offset`, every field of it. Nothing is counted: the reader has read this header already.
pub(crate) fn local_fields(bytes: &[u8], local_offset: usize) -> Result<LocalFields<'_>, ContainerError> {
    let mut f = Fields::new(bytes, local_offset);
    if f.take(LOCAL_SIGNATURE.len())? != LOCAL_SIGNATURE {
        return Err(corrupt("there is no local header where the directory says there is one"));
    }
    f.take(2)?; // version needed
    let (flags, method) = (f.u16()?, f.u16()?);
    f.take(4)?; // time and date
    let (crc, compressed, size) = (f.u32()?, f.u32()?, f.u32()?);
    let (name_len, extra_len) = (usize::from(f.u16()?), usize::from(f.u16()?));
    let name = f.take(name_len)?;
    let extra = f.take(extra_len)?;
    Ok(LocalFields { flags, method, crc, compressed, size, name, extra, data: f.at })
}

/// The central row of `row_len` bytes at `row_offset`, read again from the file. A row that is not one, or does not fill `row_len` exactly,
/// is `zip_corrupt`.
pub(crate) fn row_fields(bytes: &[u8], row_offset: usize, row_len: usize) -> Result<RowFields<'_>, ContainerError> {
    let row = row_offset.checked_add(row_len).and_then(|end| bytes.get(row_offset..end)).ok_or_else(cut)?;
    let mut f = Fields::new(row, 0);
    if f.take(ROW_SIGNATURE.len())? != ROW_SIGNATURE {
        return Err(corrupt("there is no central directory row where the entry says its row is"));
    }
    f.take(4)?; // made by, needed
    let (flags, method) = (f.u16()?, f.u16()?);
    f.take(4)?; // time and date
    let (crc, compressed32, size32) = (f.u32()?, f.u32()?, f.u32()?);
    let (name_len, extra_len, comment_len) = (usize::from(f.u16()?), usize::from(f.u16()?), usize::from(f.u16()?));
    let disk = f.u16()?;
    f.take(6)?; // internal and external attributes
    let local32 = f.u32()?;
    let name = f.take(name_len)?;
    let extra = f.take(extra_len)?;
    let comment = f.take(comment_len)?;
    if f.at != row.len() {
        return Err(corrupt("a row of the directory is not as long as the entry says"));
    }
    Ok(RowFields { bytes: row, flags, method, crc, compressed32, size32, disk, local32, name, extra, comment })
}

/// The row's extra field as a header written anew keeps it: its ZIP64 records left out (this crate writes no ZIP64). Its Unicode path
/// records are kept: the reader has checked them against the name as written, which is the name the header keeps.
pub(crate) fn row_extra_kept(area: &[u8], work: &mut Work) -> Vec<u8> {
    without(area, &[EXTRA_ZIP64], work)
}

/// A local header's extra field as a header written anew keeps it: its ZIP64 records left out, and its Unicode path records too. The reader
/// never reads a local Unicode path, and one that named nothing in the file (its checksum is of the local name, which may not be the
/// row's) could name something once the header holds the row's name; the row's own field, which was checked, says what the name is.
pub(crate) fn local_extra_kept(area: &[u8], work: &mut Work) -> Vec<u8> {
    without(area, &[EXTRA_ZIP64, EXTRA_UNICODE_PATH], work)
}

/// An extra field area with the records of `ids` left out and every other record kept, in order. The records are walked once; bytes at the
/// end too few to be a record, or a record that runs past the area, end the walk and are left out, as the reader leaves them unread.
fn without(area: &[u8], ids: &[u16], work: &mut Work) -> Vec<u8> {
    let mut kept = Vec::with_capacity(area.len());
    let mut rest = area;
    while let Ok((id, _, after)) = extra_record(rest) {
        work.local_extra_records = work.local_extra_records.saturating_add(1);
        // A record is kept or left out whole, by its id: its header and body are the bytes before what follows it.
        if !ids.contains(&id) {
            kept.extend_from_slice(rest.get(..rest.len().saturating_sub(after.len())).unwrap_or_default());
        }
        rest = after;
    }
    kept
}

/// The body of the first ZIP64 record of an extra field area (APPNOTE 4.5.3), by the walk the reader makes of an area: a record that runs
/// past the area, or bytes too few to be one, end it. The reader has walked the rows' areas, and a local header's is walked only by a copy,
/// so each record this walk looks at is counted (`Work::local_extra_records`).
pub(crate) fn zip64_record<'a>(area: &'a [u8], work: &mut Work) -> Option<&'a [u8]> {
    let mut rest = area;
    while let Ok((id, body, after)) = extra_record(rest) {
        work.local_extra_records = work.local_extra_records.saturating_add(1);
        if id == EXTRA_ZIP64 {
            return Some(body);
        }
        rest = after;
    }
    None
}

/// The two sizes a local header's ZIP64 record gives, the uncompressed size first (APPNOTE 4.5.3: in a local header the record holds both).
/// `None` when the record is too short for both.
pub(crate) fn zip64_sizes(body: &[u8]) -> Option<(u64, u64)> {
    let mut f = Fields::new(body, 0);
    Some((f.u64().ok()?, f.u64().ok()?))
}

/// The length of the data descriptor at `at` (APPNOTE 4.3.9), when one is there **in the form its local header announces** that states this
/// checksum and these sizes and ends at or before `limit`. The form is the local header's to say (APPNOTE 4.3.9.2): sizes of 8 bytes each when
/// the header holds a ZIP64 record (`wide`), of 4 bytes when it does not; a streaming reader, which walks the file from local header to local
/// header, reads the descriptor so and then looks for the next header. The signature is optional (4.3.9.3), so the form with it is tried
/// first and then the form without. `None` when neither matches. The bytes are compared and nothing else is read, so a descriptor is kept
/// only when it says what the row says, in the form the header says it has.
pub(crate) fn descriptor_len(bytes: &[u8], at: usize, limit: usize, crc: u32, compressed: u64, size: u64, wide: bool) -> Option<usize> {
    for signed in [true, false] {
        let mut f = Fields::new(bytes, at);
        if signed && f.u32().ok() != Some(DESCRIPTOR_SIGNATURE) {
            continue;
        }
        let Ok(stated_crc) = f.u32() else { continue };
        let sizes = if wide { f.u64().and_then(|c| Ok((c, f.u64()?))) } else { f.u32().and_then(|c| Ok((u64::from(c), u64::from(f.u32()?)))) };
        if stated_crc == crc && sizes.ok() == Some((compressed, size)) && f.at <= limit {
            return Some(f.at.saturating_sub(at));
        }
    }
    None
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/container/src/zip/dir/kani_k1.rs"]
mod kani_k1;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/container/src/zip/dir/kani_k2.rs"]
mod kani_k2;
