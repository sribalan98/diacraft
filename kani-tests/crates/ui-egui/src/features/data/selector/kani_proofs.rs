//! The cell of the custom range's grid under the pointer (`cell_at`) and a cell's address as the range field writes and reads it
//! (`letters`, `address`). Harnesses: `any_pointer_names_a_cell_of_the_grid`, `a_press_inside_a_drawn_row_names_that_row`, `a_press_inside_a_drawn_column_names_that_column`,
//! `a_column_of_one_letter_is_read_back_from_its_address`, and `address_reads_every_ascii_text_of_two_characters` (to six). A text of one character is no cell by reading
//! (a letter alone has no digit, a digit alone no letter).
//!
//! **Not proved here:** `skipped` (`None` exactly when nothing is ticked: one `any`, then `then`, which holds by reading; its unit test holds it); `chosen_cells` and `range_text`
//! (`format!` and texts); `address` of texts with characters past ASCII (none is a digit or a capital letter, so such a text gives `None` by reading). Out of reach: the
//! round trip of the columns of two letters (26 to 701) and of three letters up to `XFD` (702 to 16,383): CBMC ran out of memory on both, also with the loops unwound only
//! once past the text (the `Vec` of letters that `letters` collects into a `String`).
use super::*;

/// `address` of `letters(column)` and `1`, for **every** column of this many letters: the first row of that column. Each harness has its loops unwound once more than
/// its text has characters (at 6, CBMC ran out of memory). Of one letter only: two and three letters ran out of memory also so (see the module notes).
macro_rules! round_trips {
    ($($name:ident: $from:literal .. $to:literal, unwind $unwind:tt),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::unwind($unwind)]
            fn $name() {
                let column: usize = kani::any();
                kani::assume(($from..$to).contains(&column));
                let mut text = letters(column);
                text.push('1');
                assert!(address(&text) == Some((0, column)));
                kani::cover!(column == $to - 1, "the last column of this many letters");
            }
        )*
    };
}

round_trips! {
    a_column_of_one_letter_is_read_back_from_its_address: 0..26, unwind 3,
}

/// `address` for **every** ASCII text of this many characters: it never panics, and it reads a cell exactly when the text is one to three capital letters and then digits
/// of a value of 1 or more (so `A0`, `a1`, `ABCD1`, `A1B` and `A+1` are none), the column below 18,278 (`ZZZ`). One harness for each length.
macro_rules! texts {
    ($($name:ident: $n:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::unwind(9)]
            fn $name() {
                let bytes: [u8; $n] = kani::any();
                kani::assume(bytes.is_ascii());
                let Ok(text) = String::from_utf8(bytes.to_vec()) else { return };
                let got = address(&text);
                assert!(got == address_by_bytes(&bytes));
                if let Some((_, column)) = got {
                    assert!(column < 18_278);
                }
                kani::cover!(got.is_some(), "a cell");
                kani::cover!(got.is_none(), "no cell");
            }
        )*
    };
}

texts! {
    address_reads_every_ascii_text_of_two_characters: 2,
    address_reads_every_ascii_text_of_three_characters: 3,
    address_reads_every_ascii_text_of_four_characters: 4,
    address_reads_every_ascii_text_of_five_characters: 5,
    address_reads_every_ascii_text_of_six_characters: 6,
}

/// A whole or half point within 32,768 points of the screen's origin, where the grid's scrolled area may put its corner (the grid is 3,788 by 20,020 points): every sum and
/// difference of the presses below is then exact.
fn half_point() -> f32 {
    let halves: i32 = kani::any();
    kani::assume((-65_536..=65_536).contains(&halves));
    halves as f32 / 2.0
}

/// `cell_at` for a pointer and a corner of the grid at **any** point an `f32` holds, NaN and both infinities included: always a cell of the grid. Kani fails a NaN made from
/// two infinities of one sign (the pointer's less the corner's), which Rust makes and `cell_at` then takes as it takes any NaN: a pointer at no number stands for it.
#[kani::proof]
fn any_pointer_names_a_cell_of_the_grid() {
    let origin = pos2(kani::any(), kani::any());
    let at = pos2(kani::any(), kani::any());
    kani::assume(!(at.x.is_infinite() & (at.x == origin.x)) & !(at.y.is_infinite() & (at.y == origin.y)));
    let (row, column) = cell_at(origin, at);
    assert!(row < GRID_ROWS);
    assert!(column < GRID_COLUMNS);
    kani::cover!(at.y.is_nan() & at.x.is_nan(), "a pointer at no number");
    kani::cover!((row == GRID_ROWS - 1) & (column == GRID_COLUMNS - 1), "the last cell");
    kani::cover!((row == 0) & (column == 0) & (at.y > origin.y + CELL.y), "the first cell under its heading");
}

/// `cell_at` for a press at **every** whole point inside a row's cell as `draw_cells` draws it, the grid's corner at any half point within 32,768 points: it names that row.
/// The columns have a harness of their own, with the rows fixed.
#[kani::proof]
fn a_press_inside_a_drawn_row_names_that_row() {
    let row: usize = kani::any();
    kani::assume(row < GRID_ROWS);
    let down: u8 = kani::any();
    kani::assume(f32::from(down) < CELL.y);
    let origin = pos2(0.0, half_point());
    let top = origin.y + CELL.y * (row as f32 + 1.0);
    let (got, column) = cell_at(origin, pos2(ROW_NUMBERS, top + f32::from(down)));
    assert!(got == row);
    assert!(column == 0);
    kani::cover!(row == GRID_ROWS - 1, "the last row");
    kani::cover!(f32::from(down) == CELL.y - 1.0, "the last whole point of a row");
}

/// `cell_at` for a press at **every** whole point inside a column's cell as `draw_cells` draws it, the grid's corner at any half point within 32,768 points: it names that
/// column.
#[kani::proof]
fn a_press_inside_a_drawn_column_names_that_column() {
    let column: usize = kani::any();
    kani::assume(column < GRID_COLUMNS);
    let across: u8 = kani::any();
    kani::assume(f32::from(across) < CELL.x);
    let origin = pos2(half_point(), 0.0);
    let left = origin.x + ROW_NUMBERS + CELL.x * column as f32;
    let (row, got) = cell_at(origin, pos2(left + f32::from(across), CELL.y));
    assert!(got == column);
    assert!(row == 0);
    kani::cover!(column == GRID_COLUMNS - 1, "the last column");
    kani::cover!(f32::from(across) == CELL.x - 1.0, "the last whole point of a column");
}

/// What `address` should make of `text`, worked byte by byte: one to three capital letters, then only digits, whose value is 1 or more.
fn address_by_bytes(text: &[u8]) -> Option<(usize, usize)> {
    let split = text.iter().position(u8::is_ascii_digit)?;
    let (letters, digits) = text.split_at(split);
    if letters.is_empty() || letters.len() > 3 || !letters.iter().all(u8::is_ascii_uppercase) || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let column = letters.iter().fold(0usize, |n, &b| n * 26 + usize::from(b - b'A' + 1));
    let row = digits.iter().fold(0usize, |n, &b| n * 10 + usize::from(b - b'0'));
    Some((row.checked_sub(1)?, column - 1))
}
