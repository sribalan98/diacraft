//! One axis's behaviour (`XCon` or `YCon`), read.

use super::Keeps;

/// One axis's behaviour (`XCon` or `YCon`), read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Behavior {
    /// The number the cell holds, rounded to a whole number when it is one within reach of the `u8`s; `None` for one that is not (it reads as 0).
    pub code: Option<u8>,
    pub keeps: Keeps,
    /// The handle does not move on this axis (1 and 6).
    pub held: bool,
    /// The handle is hidden (5 to 9).
    pub hidden: bool,
}

impl Behavior {
    /// The behaviour of the whole number `code`: 0 to 9 by the table, any other as 0.
    pub const fn of_code(code: u8) -> Behavior {
        let known = code <= 9;
        let base = if known { code % 5 } else { 0 };
        let keeps = match base {
            2 => Keeps::Low,
            3 => Keeps::Middle,
            4 => Keeps::High,
            _ => Keeps::Proportion,
        };
        Behavior { code: Some(code), keeps, held: base == 1, hidden: known && code >= 5 }
    }

    /// The behaviour a cell's number gives: a whole number of a byte by [`Behavior::of_code`], anything else (a fraction, a negative, a number too large, no number)
    /// as 0, with no code.
    pub(crate) fn of_number(n: f64) -> Behavior {
        let rounded = n.round();
        if n.is_finite() && (0.0..=255.0).contains(&rounded) && (n - rounded).abs() < 1.0e-9 {
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole number from 0 to 255: the cast keeps it")]
            return Behavior::of_code(rounded as u8);
        }
        Behavior { code: None, ..Behavior::of_code(0) }
    }
}
