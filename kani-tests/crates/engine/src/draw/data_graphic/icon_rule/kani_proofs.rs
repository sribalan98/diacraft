//! The icon number an IF of a chain gives, `icon_number`: a number in the icon set's range. The other laws of an icon set's rules
//! (which rule holds, and the first that holds wins) are in formula text that `page_formula` writes and the formula engine works out, and that
//! text is out of Kani's reach (O).
use super::*;

/// How a number stands in the tree: written plain, after a minus, or after a plus.
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Plain,
    Minus,
    Plus,
}

/// `icon_number` for **every** number literal, NaN included, in any unit, with a power of its unit or none, written plain, after a minus or after a plus: an
/// icon number exactly for a plain or negated unitless literal with no power whose number is one of the whole numbers 0 to 4 (a negative zero is 0), and then
/// that number. The infinities are left out: `f64::fract` of one is `inf - inf`, a NaN, which Kani's NaN check reports. By reading, that NaN is not 0, so they
/// give none. This is the one smaller retry of the first form, which ran past 600 s: the same inputs, the tree let go without its drop (as `label.rs` does), and
/// the law said against the five whole numbers by name instead of through a second `fract`.
#[kani::proof]
#[kani::unwind(6)]
fn the_icon_number_of_a_literal_is_the_whole_number_from_0_to_4_it_writes() {
    let value: f64 = kani::any();
    kani::assume(!value.is_infinite());
    let pick: usize = kani::any();
    kani::assume(pick < Unit::ALL.len());
    let unit = Unit::ALL[pick];
    let power: Option<i32> = kani::any();
    let sign = [Sign::Plain, Sign::Minus, Sign::Plus][kani::any::<bool>() as usize + kani::any::<bool>() as usize];
    let literal = Expr::Number(Number::Measured { value, unit, power });
    let expr = match sign {
        Sign::Plain => literal,
        Sign::Minus => Expr::Unary(UnaryOp::Minus, Box::new(literal)),
        Sign::Plus => Expr::Unary(UnaryOp::Plus, Box::new(literal)),
    };
    let written = if sign == Sign::Minus { -value } else { value };
    let read = sign != Sign::Plus && unit == Unit::Unitless && power.is_none();
    let whole = (0..RULES).find(|&k| written == k as f64);
    let got = icon_number(&expr);
    std::mem::forget(expr);
    assert_eq!(got, if read { whole } else { None });
    kani::cover!((got == Some(0)) & (sign == Sign::Minus), "a negated 0");
    kani::cover!(got == Some(RULES - 1), "the last icon");
    kani::cover!(read & (written == RULES as f64), "one past the last icon");
    kani::cover!(read & (written > 0.0) & (written < 1.0), "a fraction");
    kani::cover!(read & (written == -1.0), "the else of a chain");
    kani::cover!((sign == Sign::Plus) & (value == 1.0) & (unit == Unit::Unitless) & power.is_none(), "a 1 after a plus");
}
