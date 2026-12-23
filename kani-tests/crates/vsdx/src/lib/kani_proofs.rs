//! Kani proof harnesses of the VSDX crate: the numbers of the comments part, as `parts::comments` reads them with `digits::<u32>`.
//! Run with `cargo xtask kani` (`docs/proofs.md`).
//! Harnesses of private functions sit beside them: `theme/entries`, `carry/write`, `write/from_model` and `write/foreign`.
//!
//! **Not proved here**, by the traps of `docs/proofs.md`: `object_number`, `greatest_number`, `may_be_id`, `local` and `carry::content_type_of`
//! (`rsplit` and `split_once`: 176 to 192 s a length for a media type); the carrier's names, `odf_entry_name_ok` (of every case of `meta.xml`,
//! `settings.xml` and `meta.xml/`, out of 20 GB), `native_entry_name_ok`, `odf_macro_name`, `odf_role_of` and `is_blob_target` (the string trap);
//! `inline_bytes` (a `RawElement`); `picture_content_type`; `without_object`, `Embeddings::natively`, `Ids::fresh`, `row_of`, `gone_row`,
//! `Frame::bound`, `Found::look`, `style_keys`, `shapes_with_data`, `carry::read::copy_cost` and `carry::read::spend` (maps, sets, caches);
//! `read_back_failed` (`to_string`); `ahead::reservation` and the counters of `Ahead` (a state behind a lock); `holds::rels_of`'s `left`. The unit
//! tests and the carrier's integration tests hold them.

use diacraft_doc::digits;

/// A byte of a comment part's number by its kind: a digit, a plus, a minus, a space or a letter.
fn number_byte(kind: u8, digit: u8) -> u8 {
    match kind % 5 {
        0 => b'0' + digit % 10,
        1 => b'+',
        2 => b'-',
        3 => b' ',
        _ => b'x',
    }
}

/// The law of `digits::<u32>` for a text of `N` bytes: a number exactly when every byte is a digit and the digits' value fits a `u32`, and then that
/// value.
fn comment_number_law<const N: usize>(bytes: [u8; N]) -> Option<u32> {
    let text = std::str::from_utf8(&bytes).unwrap_or("");
    let all_digits = bytes.iter().all(u8::is_ascii_digit);
    let mut value: u64 = 0;
    for b in bytes {
        value = value.saturating_mul(10).saturating_add(u64::from(b.wrapping_sub(b'0')));
    }
    let got = digits::<u32>(text);
    if all_digits && value <= u64::from(u32::MAX) {
        assert!(got.map(u64::from) == Some(value));
    } else {
        assert!(got.is_none());
    }
    got
}

/// A number of the comments part (an `ID`, `PageID`, `ShapeID` or `AuthorID`, digits and nothing else) for **every** text of one and of three bytes
/// by their kinds: a number exactly for digits alone, a sign or a blank refused; and none for no text.
#[kani::proof]
#[kani::unwind(12)]
fn a_comments_number_is_digits_and_nothing_else() {
    assert!(digits::<u32>("").is_none());
    let (k1, d1): ([u8; 1], [u8; 1]) = (kani::any(), kani::any());
    let one = comment_number_law([number_byte(k1[0], d1[0])]);
    let (k, d): ([u8; 3], [u8; 3]) = (kani::any(), kani::any());
    let three = comment_number_law([number_byte(k[0], d[0]), number_byte(k[1], d[1]), number_byte(k[2], d[2])]);
    kani::cover!(one == Some(9), "a digit");
    kani::cover!(three.is_some_and(|n| n < 100), "three digits from a 0");
    kani::cover!(three.is_none() & (k[0] % 5 == 1), "a plus before digits");
}

/// The same for **every** text of ten digits: the number exactly when it fits a `u32` (4,294,967,295 does, one more does not). (Eleven digits as well took 148 s at load 40;
/// they fit only from a 0, which the unit tests hold.)
#[kani::proof]
#[kani::unwind(12)]
fn a_comments_number_of_ten_digits_is_its_value_exactly_when_it_fits() {
    let ten: [u8; 10] = kani::any();
    kani::assume(ten.iter().all(u8::is_ascii_digit));
    let got = comment_number_law(ten);
    kani::cover!(got == Some(u32::MAX), "the largest");
    kani::cover!(got.is_none(), "ten digits past it");
}
