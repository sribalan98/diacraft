//! Kani proofs of the [`Cursor`] over the optional data of an EMF+ object, for **every** place, length and size: `take` gives the place of bytes that
//! end within the length and moves past them, or gives none and stays, and no sum overflows; `take_if` takes only when its bit is set, and then as
//! `take` does.

use super::Cursor;

/// `take`: `Some` exactly when the `n` bytes from the cursor's place end within its length, and then that place, past which it moves by
/// exactly `n`; on a refusal it stays. Its length never changes.
#[kani::proof]
fn a_cursor_gives_the_place_of_bytes_that_end_within_its_length_and_never_moves_back() {
    let (at, len, n): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    let mut c = Cursor { at, len };
    let got = c.take(n);
    assert!(c.len == len);
    assert!(c.at >= at);
    match got {
        Some(o) => {
            assert!(o == at);
            assert!(n <= len && o <= len - n);
            assert!(n == 0 || o < len);
            assert!(c.at == o + n);
        }
        None => {
            assert!(c.at == at);
            assert!(at.checked_add(n).is_none_or(|end| end > len));
        }
    }
    kani::cover!(got.is_some() & (c.at == len), "the last bytes taken");
    kani::cover!(at.checked_add(n).is_none(), "a size past the largest number");
    kani::cover!(got.is_some() & (n == 0) & (at == len), "nothing taken at the end");
}

/// `take_if`: with the bit clear, `Some(None)` and the cursor stays; with it set, what `take` gives from the same cursor.
#[kani::proof]
fn take_if_takes_only_when_its_bit_is_set_and_then_as_take() {
    let (at, len, n): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    let (flags, bit): (u32, u32) = (kani::any(), kani::any());
    let mut c = Cursor { at, len };
    let got = c.take_if(flags, bit, n);
    if flags & bit == 0 {
        assert!(got == Some(None));
        assert!(c.at == at);
    } else {
        let mut d = Cursor { at, len };
        assert!(got == d.take(n).map(Some));
        assert!(c.at == d.at);
    }
}
