//! Kani proof that one more scratch hold is let in exactly when it and the holds before it fit the limit ([`scratch_room`]), for every three `u64`.
//! The sum and the room left are exact, and a sum past `u64::MAX` is refused.

use super::scratch_room;

/// Only the arithmetic used before model accounting in Live::admitted_scratch.
#[kani::proof]
fn import_scratch_room_requires_the_combined_hold_to_fit() {
    let (limit, held, additional): (u64, u64, u64) = kani::any();
    let combined = u128::from(held) + u128::from(additional);
    let max = u128::from(limit);
    let result = scratch_room(limit, held, additional);
    if combined <= max {
        let (scratch, remaining) = result.unwrap();
        assert_eq!(u128::from(scratch), combined);
        assert_eq!(u128::from(remaining), max - combined);
    } else {
        assert!(result.is_none());
    }
    kani::cover!((limit == 0) & (combined == 0), "zero limit and zero holds");
    kani::cover!((held > 0) & (additional > 0) & (combined == max), "nonempty exact fit");
    kani::cover!((combined == max + 1) & (combined <= u128::from(u64::MAX)), "one byte short without overflow");
    kani::cover!((limit == u64::MAX) & (combined > max), "overflow even at the maximum limit");
    kani::cover!((held > limit) & (additional == 0), "previous hold already over limit");
    kani::cover!((additional > 0) & (combined < max), "positive headroom");
}
