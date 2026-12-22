use super::*;

pub(super) fn grid(spaces: u32) -> Grid {
    Grid { id: 1, left: 0.0, bottom: 0.0, width: WIDTH, height: FIXED_HEIGHT + ROW_PITCH * f64::from(spaces / 2), spaces }
}

#[test]
fn a_pin_is_aimed_within_half_a_pitch_and_at_the_nearest() {
    let g = [grid(12)];
    let one = g[0].middle(1);
    let aimed = |pin: P, double: bool| aim(&g, pin, double).map(|(_, place)| place.first);
    assert_eq!(aimed((one.0, one.1), false), Some(1));
    assert_eq!(aimed((one.0 + 0.64, one.1 + 0.26), false), Some(1), "half a pitch is in");
    assert_eq!(aimed((one.0, one.1 + 0.27), false), None, "above the first row");
    assert_eq!(aimed((one.0 - 0.65, one.1), false), None, "left of the left column");
    // On the line between two rows, the lower number.
    assert_eq!(aimed((one.0, one.1 - 0.26), false), Some(1));
    // A double-pole breaker: the pair of the column whose common middle is nearest.
    assert_eq!(aimed((one.0, one.1), true), Some(1));
    assert_eq!(aimed(g[0].middle(12), true), Some(10));
    assert_eq!(aimed(g[0].centre(Place { first: 5, double: true }), true), Some(5));
    // Halfway between two pairs, the lower.
    assert_eq!(aimed(g[0].middle(5), true), Some(3));
}

#[test]
fn two_enclosures_take_the_nearer_space() {
    let mut other = grid(8);
    other.id = 2;
    other.left = 1.0;
    let grids = [grid(8), other];
    let pin = (other.middle(1).0 - 0.1, other.middle(1).1);
    assert_eq!(aim(&grids, pin, false).map(|(index, place)| (index, place.first)), Some((1, 1)));
}

#[test]
fn a_name_is_cut_and_cleaned() {
    assert_eq!(cut_name("  Kitchen \n"), "Kitchen");
    assert_eq!(cut_name("a\tb\u{fffe}c"), "a b c");
    assert_eq!(cut_name(&"x".repeat(500)).chars().count(), MAX_NAME_CHARS);
    assert_eq!(cut_name("\u{1}\u{2}"), "");
}
