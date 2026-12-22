use diacraft_engine::draw::conn_points::DEFAULT_MIN_GAP;
use serde_json::json;

use super::super::tests::{edge, shape};
use super::*;
use crate::edit::connectors::conn_edges::{Facts, NOTHING_TO_HALVE, Target, no_room, notice_of, past_cap, verdict_of};
use diacraft_engine::draw::conn_points::EdgeKind;

#[test]
fn a_doubling_needs_room_and_a_shape_that_takes_the_points_and_a_halving_a_point_a_doubling_made() {
    let mut crowded = edge(1, EdgeKind::Straight, &[(1.0, 0.0), (1.0, 1.0)], 0, Some(1));
    crowded.gap = 0.05;
    let room = shape(1, vec![edge(0, EdgeKind::Straight, &[(0.0, 0.0), (1.0, 0.0)], 2, None), crowded]);
    let facts = Facts::Read(vec![room]);
    let on = |act, target| verdict_of(&facts, act, target, DEFAULT_MIN_GAP);
    assert_eq!(on(Act::Double, Target::Edge { shape: 1, edge: 0 }), Ok(()));
    let none = on(Act::Double, Target::Edge { shape: 1, edge: 1 }).unwrap_err();
    assert_eq!(none, "no edge has room: a doubling would put points 1.27 mm apart, under the minimum of 3 mm (Options)");
    assert_eq!(on(Act::Halve, Target::Edge { shape: 1, edge: 1 }), Ok(()));
    assert_eq!(on(Act::Halve, Target::Edge { shape: 1, edge: 0 }), Err(NOTHING_TO_HALVE.to_owned()));
    assert_eq!(on(Act::Double, Target::Every), Ok(()));
    assert_eq!(on(Act::Halve, Target::Every), Ok(()));
    // An edge the answer does not hold is not refused by the window: the engine's words say.
    assert_eq!(on(Act::Double, Target::Edge { shape: 9, edge: 0 }), Ok(()));
    // A shape at the cap: its doubling would pass 256.
    let mut full = shape(3, vec![edge(0, EdgeKind::Straight, &[(0.0, 0.0), (1.0, 0.0)], 2, None)]);
    full.points = 255;
    full.can_double = false;
    let words = verdict_of(&Facts::Read(vec![full]), Act::Double, Target::Every, DEFAULT_MIN_GAP).unwrap_err();
    assert!(words.contains("shape 3 would have 257 connection points"), "{words}");
}

#[test]
fn what_the_window_did_not_read_is_left_on_and_a_connector_alone_is_not() {
    let unread = Facts::Unread;
    assert_eq!(verdict_of(&unread, Act::Halve, Target::Every, 0.118), Ok(()));
    let mut refused = shape(5, Vec::new());
    refused.refused = Some("shape 5 is a line or a connector: connection points are put on two-dimensional shapes".to_owned());
    let facts = Facts::Read(vec![refused]);
    let words = verdict_of(&facts, Act::Double, Target::Every, 0.118).unwrap_err();
    assert!(words.contains("connector"), "{words}");
    let mut truncated = shape(6, vec![edge(0, EdgeKind::Straight, &[(0.0, 0.0), (1.0, 0.0)], 0, None)]);
    truncated.truncated = true;
    assert_eq!(
        verdict_of(&Facts::Read(vec![truncated]), Act::Halve, Target::Every, 0.118),
        Ok(()),
        "a shape with more edges than are listed is not known to be unable"
    );
}

#[test]
fn the_notice_says_what_changed() {
    let one = json!({"shapes": [{"id": 3, "edges": [{"edge": 2, "before": 1, "after": 3}], "points_before": 4, "points_after": 6, "skipped": null, "skipped_edges": []}]});
    assert_eq!(notice_of(Act::Double, &one), "Connection points doubled on 1 edge of shape 3 (1 to 3)");
    let edges = json!({"shapes": [{"id": 3, "edges": [{"edge": 0}, {"edge": 1}], "points_before": 4, "points_after": 8, "skipped": null, "skipped_edges": []}]});
    assert_eq!(notice_of(Act::Halve, &edges), "Connection points halved on 2 edges of shape 3 (4 to 8 points in all)");
    let two = json!({"shapes": [
        {"id": 3, "edges": [{"edge": 0}], "points_before": 4, "points_after": 6, "skipped": null, "skipped_edges": []},
        {"id": 4, "edges": [{"edge": 0}, {"edge": 1}], "points_before": 4, "points_after": 8, "skipped": null, "skipped_edges": [{"edge": 2}]},
        {"id": 5, "edges": [], "points_before": 4, "points_after": 4, "skipped": "shape 5 is a group", "skipped_edges": []},
    ]});
    let said = notice_of(Act::Double, &two);
    assert_eq!(
        said,
        "Connection points doubled on 3 edges of 2 shapes (8 to 14 points in all). shape 5 is a group. 1 edge had no room under the minimum distance (Options)"
    );
    assert_eq!(notice_of(Act::Double, &json!({"shapes": []})), "No connection points were doubled");
    // What the window words itself is drawable by any face: ASCII, with no arrow.
    for text in [notice_of(Act::Double, &one), notice_of(Act::Halve, &edges), no_room(0.05, DEFAULT_MIN_GAP), past_cap(3, 255, 2)] {
        assert!(text.is_ascii(), "{text}");
    }
}
