use super::*;

pub(super) fn edge(number: u32, kind: EdgeKind, path: &[(f64, f64)], adds: u32, newest: Option<u8>) -> EdgeInfo {
    EdgeInfo {
        edge: number,
        kind,
        section: Some(0),
        rows: (0, 1),
        steps: 1,
        length: 1.0,
        from: path.first().copied().unwrap_or((0.0, 0.0)),
        to: path.last().copied().unwrap_or((0.0, 0.0)),
        path: path.to_vec(),
        points: Vec::new(),
        added: Vec::new(),
        newest,
        gap: 0.5,
        adds,
    }
}

pub(super) fn shape(id: u32, edges: Vec<EdgeInfo>) -> ShapeEdges {
    let can_double = edges.iter().any(|e| e.adds > 0);
    let can_halve = edges.iter().any(|e| e.newest.is_some());
    ShapeEdges { id, refused: None, edges, other: Vec::new(), points: 4, can_double, can_halve, truncated: false }
}

#[test]
fn the_nearest_edge_within_reach_is_picked_and_a_tie_goes_to_the_earlier() {
    let square = shape(
        1,
        vec![
            edge(0, EdgeKind::Straight, &[(0.0, 0.0), (1.0, 0.0)], 1, None),
            edge(1, EdgeKind::Straight, &[(1.0, 0.0), (1.0, 1.0)], 1, None),
            edge(2, EdgeKind::Straight, &[(1.0, 1.0), (0.0, 1.0)], 1, None),
            edge(3, EdgeKind::Straight, &[(0.0, 1.0), (0.0, 0.0)], 1, None),
        ],
    );
    let shapes = [square];
    assert_eq!(nearest_edge(&shapes, (0.5, 0.01), 0.05), Some((1, 0)));
    assert_eq!(nearest_edge(&shapes, (1.02, 0.5), 0.05), Some((1, 1)));
    assert_eq!(nearest_edge(&shapes, (0.0, 0.0), 0.05), Some((1, 0)), "the corner is on the first edge and the last: the earlier");
    assert_eq!(nearest_edge(&shapes, (0.5, 0.5), 0.05), None, "inside, past the reach");
    for odd in [f64::NAN, f64::INFINITY] {
        assert_eq!(nearest_edge(&shapes, (odd, 0.0), 0.05), None);
        assert_eq!(nearest_edge(&shapes, (0.5, 0.0), odd), None);
    }
    assert_eq!(nearest_edge(&shapes, (0.5, 0.0), 0.0), None);
}

#[test]
fn a_closed_edge_is_joined_last_to_first() {
    let ring = shape(2, vec![edge(0, EdgeKind::Closed, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)], 2, None)]);
    // The side from the last place back to the first is part of the edge.
    assert_eq!(nearest_edge(&[ring], (0.5, 0.5), 0.01), Some((2, 0)));
}

#[test]
fn a_call_names_an_action_and_a_target_in_words() {
    let parse = |v: Value| request_of(v.as_object().unwrap());
    assert_eq!(parse(json!({"action": "double"})).unwrap(), (Act::Double, Aim::Pointer));
    assert_eq!(parse(json!({"action": "halve", "target": "all"})).unwrap(), (Act::Halve, Aim::All));
    assert_eq!(parse(json!({"action": "double", "target": "menu"})).unwrap(), (Act::Double, Aim::Menu));
    for (params, words) in [
        (json!({}), "missing `action`"),
        (json!({"action": 5}), "must be text"),
        (json!({"action": "set_count"}), "set_count was dropped: double or halve"),
        (json!({"action": "triple"}), "`double` or `halve`"),
        (json!({"action": "double", "target": "left"}), "`pointer`"),
        (json!({"action": "double", "target": 3}), "must be text"),
    ] {
        let refused = parse(params.clone()).unwrap_err().to_string();
        assert!(refused.contains(words), "{params}: {refused}");
    }
}
