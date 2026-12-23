use super::super::tests::{picture, region, square};
use super::super::{Clips, Kept};
use super::*;

#[test]
fn work_past_the_budget_is_not_done_and_what_it_was_for_is_not_known() {
    let picture = picture(vec![square(0.0, 0.0, 200.0, 200.0)]);
    let mut clips = Clips::new(&picture);
    let mut sweeps = Sweeps { left: LEAST_WORK };
    assert!(matches!(clips.fill(1, &region(100.0, 0.0, 300.0, 100.0), &mut sweeps), Kept::Unknown));
    assert_eq!(sweeps.left, 0);
    assert!(Sweeps::default().allow(usize::MAX).is_none());
}
