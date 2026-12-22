//! Kani proof of the share a theme's DrawingML percentage gives an effect cell (`share`: the reflection's size and transparency, a sketch's
//! changes), for every `i64` a part may state.

use diacraft_units::Unit;

use super::{SHARE, share};
use crate::eval::values::value::Value;

/// For every `i64`: a plain number from 0 to 1 and never NaN, an infinity or a negative zero; 0 for a percentage of 0 or less, 1 for one of
/// 100000 or more, and strictly between for one between.
#[kani::proof]
fn a_drawingml_percentage_is_a_share_from_0_to_1() {
    let n: i64 = kani::any();
    let Value::Number(q) = share(n) else { panic!("share gives a number") };
    let x = q.stored;
    assert!(q.unit == Unit::Unitless);
    assert!(x.is_finite());
    assert!((0.0..=1.0).contains(&x));
    if n <= 0 {
        assert!(x.to_bits() == 0);
    } else if n >= SHARE as i64 {
        assert!(x == 1.0);
    } else {
        assert!((x > 0.0) & (x < 1.0));
    }
    kani::cover!(n == i64::MIN, "the least percentage");
    kani::cover!(n == i64::MAX, "the largest percentage");
    kani::cover!(n == 50_000, "a half");
    kani::cover!(n == 99_999, "just below the whole");
}
