use super::super::{Widths, plan, tests::w};
use super::*;

/// Whether the row at `levels` is wider than `avail`: the case where even the smallest sizes do not fit and the row scrolls.
fn overflows(groups: &[Widths], levels: &[Level], avail: f32) -> bool {
    groups.iter().zip(levels).map(|(g, l)| g.at(*l)).sum::<f32>() > avail + 0.5
}

#[test]
fn everything_stays_full_when_it_fits() {
    let groups = [w(100.0, 60.0, 40.0), w(200.0, 120.0, 40.0)];
    assert_eq!(plan(&groups, 300.0), vec![Level::Full; 2]);
}

#[test]
fn groups_shrink_from_the_right_first() {
    let groups = [w(100.0, 60.0, 40.0), w(100.0, 60.0, 40.0), w(100.0, 60.0, 40.0)];
    // 300 needs to lose 60 to fit 240: the last group goes compact (-40), then the middle (-40).
    assert_eq!(plan(&groups, 240.0), vec![Level::Full, Level::Compact, Level::Compact]);
    // Under all compact (180), the groups fold from the right.
    let levels = plan(&groups, 150.0);
    assert_eq!(levels.last(), Some(&Level::Folded));
    assert!(!overflows(&groups, &levels, 150.0));
}

#[test]
fn room_is_given_back_when_a_fold_made_more_than_needed() {
    let groups = [w(100.0, 90.0, 40.0), w(300.0, 250.0, 40.0)];
    // Folding the wide last group frees 260; the first group fits full again.
    assert_eq!(plan(&groups, 150.0), vec![Level::Full, Level::Folded]);
}

#[test]
fn a_row_that_cannot_fit_is_reported() {
    let groups = [w(100.0, 60.0, 50.0), w(100.0, 60.0, 50.0)];
    let levels = plan(&groups, 60.0);
    assert_eq!(levels, vec![Level::Folded, Level::Folded]);
    assert!(overflows(&groups, &levels, 60.0));
}
