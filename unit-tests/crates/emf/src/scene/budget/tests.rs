use super::*;
use craft_geom::FillRule;
use craft_pathops::BoolOp;
use diacraft_color::Rgba;
use kurbo::{Rect, Shape as _};

use crate::limits::{MAX_CUT_WORK, MAX_CUTS, MAX_SCENE_VISITS};
use crate::scene::tests::{a_run, a_shape, square, under_all};
use crate::scene::{Scene, Under};

#[test]
fn a_fill_is_cut_over_the_layers_top_first() {
    let mut s = Scene::default();
    s.fill(square(0.0, 0.0, 100.0, 100.0), false, Under::Solid(Rgba::WHITE));
    s.fill(square(50.0, 0.0, 150.0, 100.0), false, Under::Solid(Rgba { r: 1, g: 2, b: 3, a: 255 }));
    let pieces = s.cut(&square(25.0, 25.0, 175.0, 75.0), false).unwrap();
    let boxes: Vec<(Rect, bool)> =
        pieces.iter().map(|p| (p.path.as_ref().unwrap().bounding_box(), matches!(p.under, Some(Under::Solid(c)) if c.r == 1))).collect();
    assert_eq!(boxes.len(), 3);
    assert_eq!(boxes[0], (Rect::new(50.0, 25.0, 150.0, 75.0), true));
    assert_eq!(boxes[1], (Rect::new(25.0, 25.0, 50.0, 75.0), false));
    assert_eq!(boxes[2], (Rect::new(150.0, 25.0, 175.0, 75.0), false));
    assert!(pieces[2].under.is_none());
    assert_eq!(s.budget.cuts, 4);
}

#[test]
fn the_picture_s_looks_at_layers_and_text_are_capped() {
    let mut s = Scene::default();
    s.fill(square(0.0, 0.0, 10.0, 10.0), false, Under::Solid(Rgba::WHITE));
    s.fill(square(20.0, 0.0, 30.0, 10.0), false, Under::Solid(Rgba::WHITE));
    s.budget.visits = MAX_SCENE_VISITS - 1;
    // One look is left, and the fill would need two: it is not cut, and no later fill is.
    assert!(s.cut(&square(40.0, 0.0, 50.0, 10.0), false).is_err());
    assert!(s.cut(&square(40.0, 0.0, 50.0, 10.0), false).is_err());
    let mut fresh = Scene::default();
    fresh.fill(square(0.0, 0.0, 10.0, 10.0), false, Under::Solid(Rgba::WHITE));
    assert_eq!(fresh.cut(&square(40.0, 0.0, 50.0, 10.0), false).map(|p| p.len()).ok(), Some(1));
    assert_eq!(fresh.budget.visits, 1);
}

#[test]
fn the_picture_s_cuts_are_capped() {
    let mut b = Budget { cuts: MAX_CUTS, ..Budget::default() };
    let a = square(0.0, 0.0, 2.0, 2.0);
    assert!(b.op(&a, FillRule::NonZero, &a, FillRule::NonZero, BoolOp::Intersect).is_err());
    let mut b = Budget { work: MAX_CUT_WORK - 5, ..Budget::default() };
    assert!(b.op(&a, FillRule::NonZero, &a, FillRule::NonZero, BoolOp::Intersect).is_err());
    let mut b = Budget::default();
    assert!(b.op(&a, FillRule::NonZero, &square(1.0, 1.0, 3.0, 3.0), FillRule::NonZero, BoolOp::Intersect).is_ok());
    assert_eq!((b.cuts, b.work), (1, 10));
}

#[test]
fn a_hidden_run_is_not_drawn_again_and_is_not_counted() {
    let mut s = Scene::default();
    a_run(&mut s);
    a_shape(&mut s, 200.0, 600.0);
    a_shape(&mut s, 600.0, 1100.0);
    assert_eq!(under_all(&mut s), 0);
    // The top shape takes its part by one difference, and the shape below holds what is left with no boolean.
    assert_eq!((s.redrawn, s.budget.cuts), (0, 1));
    // Hidden for good: a later fill looks at the run and at no cover.
    let looks = s.budget.visits;
    assert_eq!(under_all(&mut s), 0);
    assert_eq!(s.budget.visits, looks + 1);
}

#[test]
fn past_a_cap_a_run_is_drawn_again() {
    let two_halves = || {
        let mut s = Scene::default();
        a_run(&mut s);
        a_shape(&mut s, 200.0, 600.0);
        a_shape(&mut s, 600.0, 1100.0);
        s
    };
    // No boolean left.
    let mut s = two_halves();
    s.budget.cuts = MAX_CUTS;
    assert_eq!(under_all(&mut s), 1);
    // One look left: the run is looked at, and the test for covers has none.
    let mut s = two_halves();
    s.budget.visits = MAX_SCENE_VISITS - 1;
    assert_eq!(under_all(&mut s), 1);
}

#[test]
fn a_run_found_partly_covered_is_tested_again_only_when_a_cover_is_added() {
    let mut s = Scene::default();
    a_run(&mut s);
    a_shape(&mut s, 600.0, 1100.0);
    assert_eq!(under_all(&mut s), 1);
    assert_eq!(s.budget.cuts, 1);
    assert_eq!(under_all(&mut s), 1);
    assert_eq!(s.budget.cuts, 1, "the same covers, the same answer");
    a_shape(&mut s, 200.0, 600.0);
    assert_eq!(under_all(&mut s), 0);
    assert_eq!(s.redrawn, 2);
}
