//! Kani proof of the column a typed cell address names ([`Address::parse`]), for **every** one to three letters in either case, with or without `$`:
//! the column the letters count up to, and no address past column 16,384 (`XFD`). The row is 1 throughout.
//!
//! It is one half of the round trip of a column's letters. `range/kani_proofs.rs` proves the other half, and has the count both use (`count`).

use super::super::kani_proofs::count;
use super::*;

/// For **every** one to three ASCII letters of either case, with or without a `$` before the letters and before the row, and row 1: the address reads
/// exactly when the letters count up to at most 16,384, and then as the column they count up to, on row 1.
#[kani::proof]
#[kani::unwind(7)]
fn typed_column_letters_read_as_the_column_they_count_up_to() {
    let typed: [u8; 3] = kani::any();
    let n: usize = kani::any();
    kani::assume((1..=3).contains(&n));
    kani::assume(typed[..n].iter().all(u8::is_ascii_alphabetic));
    let (dollar_col, dollar_row): (bool, bool) = (kani::any(), kani::any());
    let mut buf = [0u8; 6];
    let mut len = 0;
    if dollar_col {
        buf[len] = b'$';
        len += 1;
    }
    for &b in &typed[..n] {
        buf[len] = b;
        len += 1;
    }
    if dollar_row {
        buf[len] = b'$';
        len += 1;
    }
    buf[len] = b'1';
    len += 1;
    let text = core::str::from_utf8(&buf[..len]);
    assert!(text.is_ok());
    let Ok(text) = text else { return };
    let value = count(&typed[..n]);
    let address = Address::parse(text);
    assert!(address.is_some() == (value <= 16_384));
    assert!(address.is_none_or(|a| a.row == 1 && a.col == value));
    let lower = typed[..n].iter().any(u8::is_ascii_lowercase);
    kani::cover!(address.is_some() & dollar_col & dollar_row & lower, "$x$1 in small letters");
    kani::cover!(address.is_none() & (n == 3), "past XFD");
}
