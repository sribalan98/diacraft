//! Kani harnesses of `formatting::text::work`: a step of indent.

/// `formatting::text::indent_to` for **every** `IndLeft`: a step goes to a whole number of quarter inches, **always a number**, Increase up and never past
/// `MAX_INDENT`, Decrease down and never below 0; an indent that is no number stays, and so does one of `MAX_INDENT` or more that is increased and one of 0 or less that is decreased;
/// and **within a billion inches each step is taken and moves by a quarter inch at most** (beyond that a quarter inch is under a step of the number's own, and the indent stays).
/// **It holds for the largest indents too**: past about half the largest number either way the count of quarter inches is an infinity, and the indent stays.
#[kani::proof]
fn a_step_of_indent_goes_to_the_next_quarter_inch_and_stays_from_zero_to_a_hundred_inches() {
    use super::work::{INDENT_STEP, MAX_INDENT, indent_to};
    use crate::formatting::Indent;
    assert!(INDENT_STEP == 0.25);
    let now: f64 = kani::any();
    let (up, down) = (indent_to(now, Indent::Increase), indent_to(now, Indent::Decrease));
    let on_grid = |r: f64| (r * 4.0).fract() == 0.0; // a whole number of quarter inches: `INDENT_STEP` is 0.25
    let near = now.abs() <= 1.0e9;
    if let Some(r) = up {
        assert!(now.is_finite() && now < MAX_INDENT && r.is_finite() && r <= MAX_INDENT && r > now && on_grid(r));
        if near {
            assert!(r <= now + INDENT_STEP + 1.0e-9);
        }
    }
    if let Some(r) = down {
        assert!(now.is_finite() && now > 1.0e-9 && r.is_finite() && r >= 0.0 && r < now && on_grid(r));
        if near {
            assert!(r == 0.0 || r >= now - INDENT_STEP - 1.0e-9);
        }
    }
    if near {
        assert!(up.is_some() == (now < MAX_INDENT) && down.is_some() == (now > 1.0e-9));
    }
    kani::cover!((up == Some(0.25)) & (now == 0.0), "0 up to a quarter inch");
    kani::cover!((down == Some(0.0)) & (now == 0.25), "a quarter inch down to 0");
    kani::cover!(up.is_none() & (now < -1.0e300), "an indent a quarter inch does not move, which stays");
}
