//! Kani proofs of two reads of a ZIP directory's bytes, for **every** offset and length up to `usize::MAX`:
//! - a central row read again (`row_fields`), in a file of 50 bytes: given exactly when it is inside the file, starts with its signature, and its
//!   name, extra field and comment fill its length;
//! - the next bytes the cursor takes ([`Fields::take`]), of 12: given exactly when they are inside the slice.
//!
//! Anything else is a `zip_corrupt` error, and no sum wraps. The models of the signatures and numbers (`stands`, `le2`, `le4`) are in
//! `zip/dir/kani_k1.rs`, with the proofs of the directory's other reads.

use core::ptr;

use super::super::kani_k1::{AREA, le2, le4, stands};
use super::super::{ROW_OFFSET_FIELD, ROW_SIGNATURE, row_fields};
use super::Fields;
use crate::ContainerError;

/// The bytes of a file whose central row (46 bytes, its signature in place) is at its start, with 4 bytes after it; the lengths of the row's
/// name, extra field and comment are at most 2 each, and every other byte is any (its first bound, 8 bytes after and lengths of 4, ran out of
/// time).
const ROW_BYTES: usize = 46 + 4;

/// `row_fields` at **any** offset and of **any** length in a file with a central row at its start: `Ok` exactly when the bytes from the offset up to
/// the length are inside the file, are 46 or more, start with the signature, and the lengths of the name, extra field and comment (written at 28,
/// 30 and 32) fill the length exactly. Then the row is those bytes; the name, extra field and comment lie one after the other after the 46, the
/// comment ending the row; the flags, method, checksum, sizes, disk and the offset of the local header are the numbers at their places, the last at
/// `ROW_OFFSET_FIELD`, the one a copy writes anew. Otherwise `zip_corrupt`: an offset and a length whose sum passes `usize::MAX` are refused.
#[kani::proof]
#[kani::unwind(6)]
fn a_central_row_is_read_again_exactly_when_its_name_extra_field_and_comment_fill_its_length_one_after_the_other() {
    let mut bytes: [u8; ROW_BYTES] = kani::any();
    bytes[..4].copy_from_slice(ROW_SIGNATURE);
    kani::assume(le2(&bytes, 28) <= 2 && le2(&bytes, 30) <= 2 && le2(&bytes, 32) <= 2);
    let at: usize = kani::any();
    let len: usize = kani::any();
    let got = row_fields(&bytes, at, len);
    let lengths = |at: usize| (usize::from(le2(&bytes, at + 28)), usize::from(le2(&bytes, at + 30)), usize::from(le2(&bytes, at + 32)));
    let fixed = at <= ROW_BYTES && len <= ROW_BYTES - at && len >= 46 && stands(&bytes, at, ROW_SIGNATURE);
    let ok = fixed && {
        let (name, extra, comment) = lengths(at);
        46 + name + extra + comment == len
    };
    assert!(got.is_ok() == ok);
    match got {
        Ok(r) => {
            let (name, extra, _) = lengths(at);
            let (name_at, extra_at, comment_at, end) = (at + 46, at + 46 + name, at + 46 + name + extra, at + len);
            assert!(ptr::eq(r.bytes, &bytes[at..end]) && ptr::eq(r.name, &bytes[name_at..extra_at]));
            assert!(ptr::eq(r.extra, &bytes[extra_at..comment_at]) && ptr::eq(r.comment, &bytes[comment_at..end]));
            assert!(r.flags == le2(&bytes, at + 8) && r.method == le2(&bytes, at + 10) && r.crc == le4(&bytes, at + 16));
            assert!(r.compressed32 == le4(&bytes, at + 20) && r.size32 == le4(&bytes, at + 24) && r.disk == le2(&bytes, at + 34));
            assert!(r.local32 == le4(&bytes, at + 42) && r.local32 == le4(r.bytes, ROW_OFFSET_FIELD));
            kani::cover!(
                (at == 0) & !r.name.is_empty() & !r.extra.is_empty() & !r.comment.is_empty(),
                "a row with a name, an extra field and a comment"
            );
            kani::cover!(at > 0, "a row found further on");
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }));
        }
    }
    kani::cover!(fixed & !ok, "fields that do not fill the length the entry gives");
    kani::cover!(at.checked_add(len).is_none(), "an offset and a length whose sum passes the largest offset");
}

/// `Fields::take` of **any** count from **any** start in 12 bytes of any value: `Ok` exactly when the bytes from the start up to the count are
/// inside the slice, and then it is that part of the slice and the cursor is past it; otherwise `zip_corrupt`, with the cursor where it was. A
/// start and a count whose sum passes `usize::MAX` are refused, not wrapped.
#[kani::proof]
fn a_take_is_ok_exactly_when_its_bytes_are_there_and_moves_the_cursor_past_them_from_any_start() {
    let bytes: [u8; AREA] = kani::any();
    let at: usize = kani::any();
    let n: usize = kani::any();
    let mut f = Fields::new(&bytes, at);
    let taken = f.take(n);
    let there = at <= AREA && n <= AREA - at;
    assert!(taken.is_ok() == there);
    match taken {
        Ok(part) => {
            assert!(ptr::eq(part, &bytes[at..at + n]) && f.at == at + n);
        }
        Err(e) => {
            assert!(matches!(e, ContainerError::ZipCorrupt { .. }) && f.at == at);
        }
    }
    kani::cover!(there & (n > 0) & (at > 0), "bytes taken from inside the slice");
    kani::cover!(!there & (at < AREA), "a count that runs past the end");
    kani::cover!(at.checked_add(n).is_none(), "a start and a count whose sum passes the largest offset");
}
