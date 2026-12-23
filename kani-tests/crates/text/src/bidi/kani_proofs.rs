//! Kani proofs of the visual order of a line of up to four clusters: [`visual_order`], with `unicode-bidi`'s reordering inside it.
//!
//! **The levels proved.** The reordering runs once for each level from the highest down to the lowest odd one, so a bound on the proof is a
//! bound on the spread of the levels. Two to four clusters take every list of levels from 0 to 3 (a left-to-right line) and from 1 to 4 (a
//! right-to-left one): both directions, with numbers and one embedding in them. One cluster takes every level, the ones past the highest the
//! algorithm has (126) included, which are read as level 0. A line with levels further apart, or deeper, is not proved here.

use super::visual_order;

/// The harness of the laws of [`check`] for a count of clusters and a lowest level. The bound is the four levels of a line from 1 to 4, or the
/// three above 0 of one from 0 to 3, and one; and no less than the clusters and one.
macro_rules! line_law {
    ($name:ident, $clusters:literal, $lowest:literal, $bound:literal) => {
        #[kani::proof]
        #[kani::unwind($bound)]
        fn $name() {
            check::<$clusters, $lowest>();
        }
    };
}

line_law!(a_left_to_right_line_of_two_clusters_shows_each_once, 2, 0, 4);
line_law!(a_left_to_right_line_of_three_clusters_shows_each_once, 3, 0, 4);
line_law!(a_left_to_right_line_of_four_clusters_shows_each_once, 4, 0, 5);
line_law!(a_right_to_left_line_of_two_clusters_shows_each_once, 2, 1, 5);
line_law!(a_right_to_left_line_of_three_clusters_shows_each_once, 3, 1, 5);
line_law!(a_right_to_left_line_of_four_clusters_shows_each_once, 4, 1, 5);

/// The laws of a line of `N` clusters of levels `LOWEST` to `LOWEST + 3`: the order names every cluster once; levels that are all even give the
/// logical order; and levels that are all 1 give its reverse.
fn check<const N: usize, const LOWEST: u8>() {
    let levels: [u8; N] = kani::any();
    let (mut all_even, mut all_1, mut all_0) = (true, true, true);
    for level in levels {
        kani::assume((level >= LOWEST) & (level <= LOWEST + 3));
        all_even &= level % 2 == 0;
        all_1 &= level == 1;
        all_0 &= level == 0;
    }
    let order = visual_order(&levels);
    assert!(order.len() == N);
    let mut seen = [false; N];
    for (place, cluster) in order.iter().copied().enumerate() {
        assert!(cluster < N);
        assert!(!seen[cluster]);
        seen[cluster] = true;
        assert!(!all_even | (cluster == place));
        assert!(!all_1 | (cluster == N - 1 - place));
    }
    kani::cover!(all_even & !all_0, "an even level above 0");
    kani::cover!(all_1, "a right-to-left line");
    kani::cover!(!all_even & !all_1, "more than one direction or depth");
}

/// A line of no clusters has no order, and one cluster of any level stands alone.
#[kani::proof]
#[kani::unwind(3)]
fn a_line_of_one_cluster_or_none_is_in_its_own_order() {
    assert!(visual_order(&[]).is_empty());
    let level: u8 = kani::any();
    let order = visual_order(&[level]);
    assert!((order.len() == 1) & (order.first() == Some(&0)));
    kani::cover!(level == 1, "a right-to-left cluster");
    kani::cover!(level == 255, "a level past the highest the algorithm has");
}
