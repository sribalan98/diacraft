//! Kani proofs of the field reads, the extra field areas, the headers a copy reads again and the data descriptor of a ZIP archive, for **every**
//! value of the bytes they are given and **every** offset and length up to `usize::MAX`, each against a model: the walks by offsets ([`records`]),
//! the numbers byte by byte (`le2`, `le4`, `le8`), signatures as numbers and parts of a slice by address and length (`core::ptr::eq`), so that no
//! comparison of slices (a `memcmp` loop) is needed.
//!
//! Bounds: areas of 4 and 8 bytes for the walks, 12 for the reads, a local header of 30 bytes with 8 or 4 after it, a row of 46 with 4 after it, and
//! a descriptor of 24 bytes at offsets that are multiples of 4 or past 12; over every offset, `local_fields`, `row_fields` and the descriptor run
//! past 300 s. **Not proved here**, past the 300 s `cargo xtask kani` gives a harness: the walks of 12 bytes (`extra_fields`, `zip64_record`: 288 and
//! 290 s) and what a header written anew keeps (`row_extra_kept`, `local_extra_kept`, through `without`: 381 s for one record of 5 bytes).

use core::ptr;

use super::rows::extra_fields;
use super::{
    DESCRIPTOR_SIGNATURE, EXTRA_UNICODE_PATH, EXTRA_ZIP64, Fields, LOCAL_SIGNATURE, descriptor_len, extra_record, local_fields, local_header,
    zip64_record, zip64_sizes,
};
use crate::ContainerError;
use crate::work::Work;

/// The fixed-width reads, one harness each: `Fields::$read` from **any** start in 12 bytes of any value is `Ok` exactly when its `$width` bytes are
/// there, is the number they make little-endian (put together byte by byte here), and moves the cursor by `$width`; otherwise `zip_corrupt`, with
/// the cursor where it was. So the conversion of the bytes taken to an array never fails.
macro_rules! read_law {
    ($($name:ident: $read:ident, $width:literal, $le:ident;)*) => {
        $(
            #[kani::proof]
            fn $name() {
                let bytes: [u8; AREA] = kani::any();
                let at: usize = kani::any();
                let mut f = Fields::new(&bytes, at);
                let read = f.$read();
                let there = at <= AREA && AREA - at >= $width;
                assert!(read.is_ok() == there);
                match read {
                    Ok(value) => {
                        assert!(value == $le(&bytes, at) && f.at == at + $width);
                    }
                    Err(e) => {
                        assert!(matches!(e, ContainerError::ZipCorrupt { .. }) && f.at == at);
                    }
                }
                kani::cover!(there & (at > 0), "a number read inside the bytes, not at their start");
                kani::cover!(!there & (at < AREA), "a number that starts inside the bytes and runs past them");
            }
        )*
    };
}

read_law! {
    a_u16_is_read_little_endian_exactly_when_its_two_bytes_are_there_from_any_start: u16, 2, le2;
    a_u32_is_read_little_endian_exactly_when_its_four_bytes_are_there_from_any_start: u32, 4, le4;
    a_u64_is_read_little_endian_exactly_when_its_eight_bytes_are_there_from_any_start: u64, 8, le8;
}

/// The bytes the reads and the single record are given.
pub(super) const AREA: usize = 12;

/// The most records an area of [`AREA`] bytes or fewer can hold: four bytes each at least.
const MOST: usize = AREA / 4;

/// The bytes of the file `local_header` reads: a header of 30 bytes and 8 after it.
const LOCAL_BYTES: usize = 30 + 8;

/// The bytes of the file `local_fields` reads: a header of 30 bytes and 4 after it (its first bound, 8 after, ran out of time).
const FIELDS_BYTES: usize = 30 + 4;

/// A record of an extra field area as the model walk finds it: where its header starts, its id, and where its body ends.
#[derive(Clone, Copy, Default)]
struct Record {
    start: usize,
    id: u16,
    end: usize,
}

/// What a walk of an area met, for the covers of each size.
struct Walked {
    /// Records walked.
    n: usize,
    /// Of them, ZIP64 records and Unicode path records.
    zip64s: usize,
    unicodes: usize,
}

/// The number of two bytes at `at`, the first the low one. Called only where the bytes are there.
pub(super) fn le2(bytes: &[u8], at: usize) -> u16 {
    u16::from(bytes[at]) | (u16::from(bytes[at + 1]) << 8)
}

/// The number of four bytes at `at`, little-endian.
pub(super) fn le4(bytes: &[u8], at: usize) -> u32 {
    u32::from(le2(bytes, at)) | (u32::from(le2(bytes, at + 2)) << 16)
}

/// The number of eight bytes at `at`, little-endian.
fn le8(bytes: &[u8], at: usize) -> u64 {
    u64::from(le4(bytes, at)) | (u64::from(le4(bytes, at + 4)) << 32)
}

/// Whether the four bytes at `at` are there and are `signature`.
pub(super) fn stands(bytes: &[u8], at: usize, signature: &[u8]) -> bool {
    at.checked_add(4).is_some_and(|end| end <= bytes.len()) && le4(bytes, at) == le4(signature, 0)
}

/// Whether two parts given are the same part of the same bytes, or both none.
fn same(a: Option<&[u8]>, b: Option<&[u8]>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => ptr::eq(a, b),
        _ => false,
    }
}

/// `extra_record` of an area of **any** length up to 12 bytes of any value: `Ok` exactly when the area holds a header of four bytes and the body
/// its size counts, and then the id is the header's first number, the body is the bytes after the header up to its size, and what follows is the
/// rest of the area; otherwise `zip_corrupt` (bytes too few to be a record, or a body that runs past the area).
#[kani::proof]
fn an_extra_record_is_its_id_and_a_body_inside_the_area_or_is_cut_short() {
    let bytes: [u8; AREA] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= AREA);
    let area = &bytes[..len];
    let whole = len >= 4 && 4 + usize::from(le2(area, 2)) <= len;
    let got = extra_record(area);
    assert!(got.is_ok() == whole);
    match got {
        Ok((id, body, after)) => {
            let end = 4 + usize::from(le2(area, 2));
            assert!(id == le2(area, 0) && ptr::eq(body, &area[4..end]) && ptr::eq(after, &area[end..]));
            kani::cover!(after.is_empty() & !body.is_empty(), "a record that fills the area");
            kani::cover!(!after.is_empty(), "a record with bytes after it");
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }));
        }
    }
    kani::cover!((len >= 4) & !whole, "a body that runs past the area");
    kani::cover!((len > 0) & (len < 4), "bytes too few for a header");
}

/// The records of `area` (at most [`AREA`] bytes) in order, and how many there are, walked by offsets: a header of four bytes (the id, then the
/// size of the body), then the body; the walk ends where fewer than four bytes are left or a body would run past the area.
fn records(area: &[u8]) -> ([Record; MOST], usize) {
    let mut found = [Record::default(); MOST];
    let (mut n, mut at) = (0, 0);
    while at + 4 <= area.len() {
        let end = at + 4 + usize::from(le2(area, at + 2));
        if end > area.len() {
            break;
        }
        found[n] = Record { start: at, id: le2(area, at), end };
        n += 1;
        at = end;
    }
    (found, n)
}

/// The body of a record the model found.
fn body(area: &[u8], record: Record) -> &[u8] {
    &area[record.start + 4..record.end]
}

/// `extra_fields` of an area of `N` bytes of any value, with **any** count of records walked before: the bodies given are those of the first ZIP64
/// record and the first Unicode path record of the model walk (each one inside the area, at the place its header says), or none when it has
/// none; every record of the walk is counted once, and there are at most N / 4 of them.
fn the_first_bodies<const N: usize>() -> Walked {
    let area: [u8; N] = kani::any();
    let before: u64 = kani::any();
    let mut work = Work { extra_records: before, ..Work::default() };
    let (zip64, unicode) = extra_fields(&area, &mut work);
    let (found, n) = records(&area);
    assert!(n <= N / 4 && work.extra_records == before.saturating_add(n as u64));
    let first = |id: u16| found[..n].iter().find(|r| r.id == id).map(|&r| body(&area, r));
    assert!(same(zip64, first(EXTRA_ZIP64)) && same(unicode, first(EXTRA_UNICODE_PATH)));
    let count = |id: u16| found[..n].iter().filter(|r| r.id == id).count();
    Walked { n, zip64s: count(EXTRA_ZIP64), unicodes: count(EXTRA_UNICODE_PATH) }
}

/// [`the_first_bodies`] of 4 bytes: one record at most, with an empty body.
#[kani::proof]
#[kani::unwind(3)]
fn a_rows_extra_field_of_four_bytes_gives_its_first_zip64_and_unicode_path_bodies_and_counts_each_record() {
    let w = the_first_bodies::<4>();
    kani::cover!(w.zip64s == 1, "a ZIP64 record");
    kani::cover!(w.unicodes == 1, "a Unicode path record");
    kani::cover!(w.n == 0, "a body that runs past the area");
}

/// [`the_first_bodies`] of 8 bytes: two records at most.
#[kani::proof]
#[kani::unwind(4)]
fn a_rows_extra_field_of_eight_bytes_gives_its_first_zip64_and_unicode_path_bodies_and_counts_each_record() {
    let w = the_first_bodies::<8>();
    kani::cover!((w.zip64s == 1) & (w.unicodes == 1), "both records");
    kani::cover!(w.zip64s == 2, "a second ZIP64 record, which does not count");
    kani::cover!((w.n == 1) & (w.zip64s == 0) & (w.unicodes == 0), "a record of another id");
}

/// `zip64_record` of an area of `N` bytes of any value, with **any** count of records walked before: the body of the first ZIP64 record of the
/// model walk, or none when it has none; the records counted are those up to that one, or all of them. Returns the records of the walk and the
/// place of the first ZIP64 record among them.
fn the_first_zip64<const N: usize>() -> (usize, Option<usize>) {
    let area: [u8; N] = kani::any();
    let before: u64 = kani::any();
    let mut work = Work { local_extra_records: before, ..Work::default() };
    let got = zip64_record(&area, &mut work);
    let (found, n) = records(&area);
    let first = found[..n].iter().position(|r| r.id == EXTRA_ZIP64);
    let walked = first.map_or(n, |i| i + 1);
    assert!(work.local_extra_records == before.saturating_add(walked as u64));
    assert!(same(got, first.map(|i| body(&area, found[i]))));
    (n, first)
}

/// [`the_first_zip64`] of 4 bytes.
#[kani::proof]
#[kani::unwind(3)]
fn the_first_zip64_record_of_four_bytes_is_found_and_the_records_walked_to_it_are_counted() {
    let (n, first) = the_first_zip64::<4>();
    kani::cover!(first == Some(0), "the ZIP64 record");
    kani::cover!((n == 1) & first.is_none(), "a record of another id");
}

/// [`the_first_zip64`] of 8 bytes.
#[kani::proof]
#[kani::unwind(4)]
fn the_first_zip64_record_of_eight_bytes_is_found_and_the_records_walked_to_it_are_counted() {
    let (n, first) = the_first_zip64::<8>();
    kani::cover!(first == Some(1), "the ZIP64 record after one of another id");
    kani::cover!((n == 2) & first.is_none(), "two records of other ids");
}

/// `zip64_sizes` of a body of **any** length up to 20 bytes of any value: two numbers exactly when the body has 16 bytes or more, the first the
/// eight bytes at its start and the second the eight after them, little-endian; `None` for a body of fewer.
#[kani::proof]
fn zip64_sizes_are_two_little_endian_numbers_exactly_when_the_body_holds_sixteen_bytes() {
    let bytes: [u8; 20] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 20);
    let got = zip64_sizes(&bytes[..len]);
    assert!(got.is_some() == (len >= 16));
    if let Some((size, compressed)) = got {
        assert!(size == le8(&bytes, 0) && compressed == le8(&bytes, 8));
    }
    kani::cover!(len == 16, "a body of the two sizes alone");
    kani::cover!(len > 16, "a body with more after the two sizes");
    kani::cover!((len >= 8) & (len < 16), "a body of one size");
}

/// A file of `N` bytes whose local header (its signature in place) is at its start; the lengths of the header's name and extra field are at most
/// `most` each, and every other byte is any.
fn a_file_with_a_local_header<const N: usize>(most: u16) -> [u8; N] {
    let mut bytes: [u8; N] = kani::any();
    bytes[..4].copy_from_slice(LOCAL_SIGNATURE);
    kani::assume(le2(&bytes, 26) <= most && le2(&bytes, 28) <= most);
    bytes
}

/// `local_header` at **any** offset of a file with a local header at its start: `Ok` exactly when the header's 30 bytes are inside the file and
/// start with the signature, and then the data starts at the offset plus 30 plus the lengths of its name and extra field (written at 26 and 28),
/// with no wrap, and the extra field's length is the one written; otherwise `zip_corrupt`. An offset up to `usize::MAX` is refused, never wrapped.
/// The header is counted, refused or not.
#[kani::proof]
#[kani::unwind(6)]
fn a_local_header_at_any_offset_says_its_data_starts_after_its_thirty_bytes_its_name_and_its_extra_field() {
    let bytes = a_file_with_a_local_header::<LOCAL_BYTES>(4);
    let at: usize = kani::any();
    let before: u64 = kani::any();
    let mut work = Work { local_headers: before, ..Work::default() };
    let got = local_header(&bytes, at, &mut work);
    assert!(work.local_headers == before.saturating_add(1));
    let read = at <= LOCAL_BYTES - 30 && stands(&bytes, at, LOCAL_SIGNATURE);
    assert!(got.is_ok() == read);
    match got {
        Ok(header) => {
            let (name, extra) = (usize::from(le2(&bytes, at + 26)), usize::from(le2(&bytes, at + 28)));
            assert!(header.data == at + 30 + name + extra && header.extra_len == extra);
            kani::cover!((at == 0) & (name > 0) & (extra > 0), "the header at the start, with a name and an extra field");
            kani::cover!(at > 0, "a header found further on");
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }));
        }
    }
    kani::cover!((at <= LOCAL_BYTES - 30) & !read, "no signature at the offset");
    kani::cover!(at.checked_add(30).is_none(), "an offset near the largest one");
}

/// `local_fields` at **any** offset of a file of [`FIELDS_BYTES`] with a local header at its start, its name and extra field at most 2 bytes each:
/// `Ok` exactly when the header's 30 bytes are inside the file and start with the signature, and its name and extra field end inside the file.
/// Then the flags, method, checksum and sizes are the numbers at their places in the header, the name is the bytes after the 30 and the extra
/// field the bytes after the name, one after the other, and the data starts after them, with no wrap.
#[kani::proof]
#[kani::unwind(6)]
fn a_local_headers_fields_are_its_bytes_and_its_name_and_extra_field_lie_one_after_the_other_inside_the_file() {
    let bytes = a_file_with_a_local_header::<FIELDS_BYTES>(2);
    let at: usize = kani::any();
    let got = local_fields(&bytes, at);
    let head = at <= FIELDS_BYTES - 30 && stands(&bytes, at, LOCAL_SIGNATURE);
    let lengths = |at: usize| (usize::from(le2(&bytes, at + 26)), usize::from(le2(&bytes, at + 28)));
    let ok = head && {
        let (name, extra) = lengths(at);
        at + 30 + name + extra <= FIELDS_BYTES
    };
    assert!(got.is_ok() == ok);
    match got {
        Ok(l) => {
            let (name, extra) = lengths(at);
            let (name_at, extra_at, data) = (at + 30, at + 30 + name, at + 30 + name + extra);
            assert!(ptr::eq(l.name, &bytes[name_at..extra_at]) && ptr::eq(l.extra, &bytes[extra_at..data]) && l.data == data);
            assert!(l.flags == le2(&bytes, at + 6) && l.method == le2(&bytes, at + 8));
            assert!(l.crc == le4(&bytes, at + 14) && l.compressed == le4(&bytes, at + 18) && l.size == le4(&bytes, at + 22));
            kani::cover!((at == 0) & (data == FIELDS_BYTES), "a name and an extra field that end the file");
            kani::cover!(at > 0, "a header found further on");
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }));
        }
    }
    kani::cover!(head & !ok, "a name or an extra field that runs past the file");
    kani::cover!(at.checked_add(30).is_none(), "an offset near the largest one");
}

/// The model of one form of a data descriptor at `at`, whatever the limit: its length (12 or 20 bytes, and 4 more for the signed form; 8-byte
/// sizes when `wide`), when it is inside the bytes, starts with the signature in the signed form, and states `crc` and `sizes` (the compressed
/// size first) little-endian.
fn stated(bytes: &[u8], at: usize, crc: u32, sizes: (u64, u64), wide: bool, signed: bool) -> Option<usize> {
    let lead = if signed { 4 } else { 0 };
    let n = lead + if wide { 20 } else { 12 };
    at.checked_add(n).filter(|&end| end <= bytes.len())?;
    let p = at + lead;
    let written = if wide { (le8(bytes, p + 4), le8(bytes, p + 12)) } else { (u64::from(le4(bytes, p + 4)), u64::from(le4(bytes, p + 8))) };
    let signature = !signed || le4(bytes, at) == DESCRIPTOR_SIGNATURE;
    (signature && le4(bytes, p) == crc && written == sizes).then_some(n)
}

/// `descriptor_len` in 24 bytes of any value, at **any** offset a multiple of 4 or past 12 (where no descriptor fits, up to `usize::MAX`), with
/// **any** limit, checksum, sizes and form: the signed form of the model when it matches and ends at or before the limit, else the form without
/// the signature, else `None`. So a length given is 12 or 16 for 4-byte sizes and 20 or 24 for 8-byte ones, the descriptor ends inside the bytes
/// and at or before the limit, and no offset or limit wraps. (Its first bound, every offset, ran out of time.)
#[kani::proof]
#[kani::unwind(4)]
fn a_data_descriptor_is_kept_exactly_when_it_states_this_checksum_and_these_sizes_in_the_form_announced_the_signed_form_first() {
    let bytes: [u8; 24] = kani::any();
    let at: usize = kani::any();
    kani::assume(at % 4 == 0 || at > 24 - 12);
    let limit: usize = kani::any();
    let crc: u32 = kani::any();
    let compressed: u64 = kani::any();
    let size: u64 = kani::any();
    let wide: bool = kani::any();
    let got = descriptor_len(&bytes, at, limit, crc, compressed, size, wide);
    let signed = stated(&bytes, at, crc, (compressed, size), wide, true);
    let plain = stated(&bytes, at, crc, (compressed, size), wide, false);
    let within = |n: Option<usize>| n.filter(|&n| at + n <= limit);
    assert!(got == within(signed).or(within(plain)));
    if let Some(n) = got {
        assert!(if wide { n == 20 || n == 24 } else { n == 12 || n == 16 });
        assert!(at + n <= limit && at + n <= bytes.len());
    }
    kani::cover!(got == Some(16), "a signed descriptor of 4-byte sizes");
    kani::cover!(got == Some(24), "a signed descriptor of 8-byte sizes");
    kani::cover!(got == Some(12), "a descriptor of 4-byte sizes with no signature");
    kani::cover!(got == Some(20), "a descriptor of 8-byte sizes with no signature");
    kani::cover!(
        plain.is_some() & (got == plain) & stands(&bytes, at, &DESCRIPTOR_SIGNATURE.to_le_bytes()),
        "a checksum that reads as the signature"
    );
    kani::cover!(got.is_none() & plain.is_some(), "a descriptor that states this checksum and these sizes and ends past the limit");
}
