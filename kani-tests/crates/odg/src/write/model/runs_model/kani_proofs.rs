//! Kani harness of the shown text a field's element holds and reads back as it is (`field_text_ok`).
//!
//! **Not proved here** (maps and sets, a trap of `docs/proofs.md`): `ModelRows::of`. The writer's tests hold it.

/// The characters of `field_text_ok`'s harness: a letter, a space, and a tab (which a line feed, a carriage return and U+2028 are alike to: white and no space).
const FIELD_KINDS: &[u8; 3] = b"a \t";

/// `runs::model::field_text_ok` (a field's shown text that the field's element can hold and the reader reads back as it is) for **every** text of `N` characters of a
/// letter, a space and a tab: exactly a text that is not empty, starts and ends with no white character, holds no white character but the space, and no two spaces in a row.
fn field_text_law<const N: usize>() -> bool {
    use super::field_text_ok;
    let kinds: [u8; N] = kani::any();
    kani::assume(kinds.iter().all(|k| usize::from(*k) < FIELD_KINDS.len()));
    let raw: [u8; N] = kinds.map(|k| FIELD_KINDS[usize::from(k)]);
    let got = field_text_ok(std::str::from_utf8(&raw).unwrap_or("\t"));
    let white = |b: u8| b != b'a';
    let want = N > 0
        && !white(raw[0])
        && !white(raw[N - 1])
        && raw.iter().all(|b| *b != b'\t')
        && raw.windows(2).all(|pair| !(white(pair[0]) && white(pair[1])));
    assert!(got == want);
    got
}

#[kani::proof]
#[kani::unwind(7)]
fn a_fields_text_of_five_characters_is_held_by_its_element_exactly_when_its_white_is_single_spaces_inside_it() {
    let got = field_text_law::<5>();
    kani::cover!(got, "a text of words between single spaces");
    kani::cover!(!got, "a text the element would not read back");
}
