use super::super::super::scene_turn::*;
use super::*;
use crate::write::splice::shapes::scene_turn::tests::*;
use diacraft_doc::{KeptStyle, RawAttrs};
use std::sync::Arc;

#[test]
fn a_path_of_curves_is_boxed_by_its_true_extent() {
    let points = path_points("M0 0 C0 1000 1000 1000 1000 0 Z", &mut Budget(MOST_WORK)).expect("a path");
    let (lo, hi) = extent2(&points);
    assert_eq!((lo, hi.0), ((0.0, 0.0), 1000.0));
    assert_near(hi.1, 750.0, 1e-9, "the curve's top, not its control points'");
    assert!(path_points("M0 0 A5 5 0 0 1 10 10", &mut Budget(MOST_WORK)).is_none());
}

#[test]
fn a_scene_that_costs_more_than_the_budget_is_not_predicted_and_says_so() {
    // A lathe of 4,000 points in 720 segments is 2.9 million points carried, past the work one scene may cost.
    let path: String = std::iter::once("M0 0".to_owned()).chain((1..4000).map(|i| format!(" L{i} {}", i % 7))).collect();
    let props = RawElement {
        name: Arc::from("style:graphic-properties"),
        attrs: RawAttrs::from_pairs([("dr3d:horizontal-segments", "720")]),
        children: Vec::new(),
    };
    let style = KeptStyle {
        family: Arc::from("auto:graphic"),
        name: Arc::from("gr2"),
        element: Arc::new(RawElement { name: Arc::from("style:style"), attrs: RawAttrs::new(), children: vec![RawNode::Element(props)] }),
    };
    let lathe = element("dr3d:rotate", &[("svg:d", path.as_str()), ("draw:style-name", "gr2")]);
    let scene = scene_in(&[("dr3d:projection", "parallel")], vec![lathe], std::slice::from_ref(&style));
    let t = run(&scene, "", (1.0, 1.0, 2.0, 2.0), 30.0, (false, false));
    assert_eq!(t.unfit, Some(Unfit::Unreadable));
    assert!(t.work <= MOST_WORK);
}
