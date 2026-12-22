//! Lanes: the way a flowchart keeps free for a connector that passes a layer.

use diacraft_layout::{Direction, Graph, Lane, Layout, Style, Work, layout, layout_lanes};
use proptest::prelude::*;

use crate::support::{graph, near, node, row, settings};

const DIRECTIONS: [Direction; 4] = [Direction::TopToBottom, Direction::LeftToRight, Direction::BottomToTop, Direction::RightToLeft];

fn laid(g: &Graph, rooms: &[f64], dir: Direction, gap: f64) -> Layout {
    layout_lanes(g, rooms, &settings(Style::Flowchart(dir), gap, gap), &mut Work::new()).unwrap()
}

/// How far the level or upright piece from `a` to `b` is from the box of shape `i`: negative inside it.
fn distance(g: &Graph, l: &Layout, i: usize, a: (f64, f64), b: (f64, f64)) -> f64 {
    let (n, at) = (&g.nodes[i], l.places[i]);
    let dx = (a.0.min(b.0) - at.0).max(at.0 - a.0.max(b.0)) - n.width / 2.0;
    let dy = (a.1.min(b.1) - at.1).max(at.1 - a.1.max(b.1)) - n.height / 2.0;
    dx.max(dy)
}

#[test]
fn a_connector_past_a_layer_has_a_lane_beside_the_shape_there() {
    // 0 -> 1 -> 2 and 0 -> 2. Catches a lane through shape 1, and one that keeps less than half the space from it.
    for dir in DIRECTIONS {
        let g = graph(row(3), &[(0, 1), (1, 2), (0, 2)]);
        let l = laid(&g, &[], dir, 1.0);
        assert!(l.lanes[0].corners.is_empty() && l.lanes[1].corners.is_empty(), "{dir:?}: {:?}", l.lanes);
        let [a, b] = l.lanes[2].corners[..] else { panic!("{dir:?}: {:?}", l.lanes[2]) };
        assert!(distance(&g, &l, 1, a, b) >= 0.5 - 1e-9, "{dir:?}: {l:?}");
        // The corners are half way between the layers, the first by shape 0.
        let (near_begin, near_end) = (distance(&g, &l, 0, a, a), distance(&g, &l, 2, b, b));
        assert!(near_begin >= 0.5 - 1e-9 && near_end >= 0.5 - 1e-9, "{dir:?}: {l:?}");
        assert!(distance(&g, &l, 0, b, b) > near_begin, "from begin to end: {dir:?}: {l:?}");
    }
}

#[test]
fn a_connector_that_points_back_has_its_lane_from_its_own_begin() {
    let g = graph(row(3), &[(0, 1), (1, 2), (2, 0)]);
    let l = laid(&g, &[], Direction::TopToBottom, 1.0);
    let lane = &l.lanes[2].corners;
    assert_eq!(lane.len(), 2, "{l:?}");
    assert!(lane[0].1 < lane[1].1, "up the page, from shape 2 to shape 0: {l:?}");
}

#[test]
fn a_label_has_its_room_beside_the_shape_it_passes() {
    let g = graph(row(3), &[(0, 1), (1, 2), (0, 2)]);
    let l = laid(&g, &[0.0, 0.0, 3.0], Direction::TopToBottom, 1.0);
    let [a, b] = l.lanes[2].corners[..] else { panic!("{l:?}") };
    assert!(distance(&g, &l, 1, a, b) >= 1.5 + 0.5 - 1e-9, "half the label and half the space: {l:?}");
    let label = l.lanes[2].label.unwrap();
    assert!(near(label.0, a.0) && near(label.1, l.places[1].1), "the label stands on the lane beside shape 1: {l:?}");
    assert_eq!(laid(&g, &[], Direction::TopToBottom, 1.0).lanes[2].label, None, "no label, no room");
    // A label of a connector that passes nothing asks for no room.
    let plain = laid(&g, &[3.0, 3.0, 0.0], Direction::TopToBottom, 1.0);
    assert_eq!(plain, laid(&g, &[], Direction::TopToBottom, 1.0));
}

#[test]
fn a_room_that_is_no_number_is_none() {
    let g = graph(row(3), &[(0, 1), (1, 2), (0, 2)]);
    for room in [f64::NAN, f64::INFINITY, -4.0] {
        assert_eq!(laid(&g, &[0.0, 0.0, room], Direction::TopToBottom, 1.0), laid(&g, &[], Direction::TopToBottom, 1.0), "{room}");
    }
}

#[test]
fn the_lanes_of_a_part_go_with_its_shapes() {
    // Two parts, the second set beside the first: its lane is as far from its shapes as the first one's is.
    let edges = [(0, 1), (1, 2), (0, 2), (3, 4), (4, 5), (3, 5)];
    let g = graph(row(6), &edges);
    let l = laid(&g, &[], Direction::TopToBottom, 1.0);
    let off = |lane: usize, shape: usize| l.lanes[lane].corners[0].0 - l.places[shape].0;
    assert!(near(off(2, 1), off(5, 4)), "{l:?}");
    assert!(!near(l.places[1].0, l.places[4].0), "{l:?}");
}

#[test]
fn the_other_styles_keep_no_lane() {
    let g = graph(row(3), &[(0, 1), (1, 2), (0, 2)]);
    for style in [Style::Radial, Style::Circular] {
        let l = layout_lanes(&g, &[1.0; 3], &settings(style, 1.0, 1.0), &mut Work::new()).unwrap();
        assert_eq!(l.lanes, vec![Lane::default(); 3]);
        assert_eq!(l.places, layout(&g, &settings(style, 1.0, 1.0)).unwrap());
    }
}

#[test]
fn a_lane_between_two_shapes_takes_no_room_and_a_label_too_wide_for_it_goes_beside_them() {
    // Shapes 1 and 2 side by side between 0 and 3, which a connector joins past them. Its lane runs between them, in the space they keep anyway; a label wider than that
    // space sends it past them on one side, and the shapes stay where they were.
    let nodes = vec![node(2.0, 1.0, 5.0, 10.0), node(2.0, 1.0, 0.0, 5.0), node(2.0, 1.0, 10.0, 5.0), node(2.0, 1.0, 5.0, 0.0)];
    let g = graph(nodes, &[(0, 1), (0, 2), (1, 3), (2, 3), (0, 3)]);
    let bare = laid(&g, &[], Direction::TopToBottom, 1.0);
    let [a, _] = bare.lanes[4].corners[..] else { panic!("{bare:?}") };
    assert!(near(a.0, (bare.places[1].0 + bare.places[2].0) / 2.0), "{bare:?}");
    assert!(near(bare.places[2].0 - bare.places[1].0, 3.0), "a space apart, not more: {bare:?}");
    let labelled = laid(&g, &[0.0, 0.0, 0.0, 0.0, 3.0], Direction::TopToBottom, 1.0);
    assert_eq!(labelled.places, bare.places, "a label takes no room");
    let [a, b] = labelled.lanes[4].corners[..] else { panic!("{labelled:?}") };
    for shape in [1, 2] {
        assert!(distance(&g, &labelled, shape, a, b) >= 1.5 + 0.5 - 1e-9, "half the label and half the space from shape {shape}: {labelled:?}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 200, ..ProptestConfig::default() })]

    #[test]
    fn connectors_across_layers_move_no_shape_of_a_chain(
        sizes in proptest::collection::vec((0.2_f64..6.0, 0.2_f64..4.0), 3..16),
        skips in proptest::collection::vec((0_u32..16, 2_u32..16, 0.0_f64..3.0), 1..20),
        dir in 0_usize..4,
        gap in 0.1_f64..3.0,
    ) {
        #[expect(clippy::cast_possible_truncation, reason = "the proptest holds at most 24 shapes")]
        let n = sizes.len() as u32;
        #[expect(clippy::cast_precision_loss, reason = "the proptest holds at most 24 shapes")]
        let nodes: Vec<_> = sizes.iter().enumerate().map(|(i, &(w, h))| node(w, h, i as f64, 0.0)).collect();
        let chain: Vec<(u32, u32)> = (0..n - 1).map(|i| (i, i + 1)).collect();
        let mut edges = chain.clone();
        let mut rooms = vec![0.0; chain.len()];
        for &(from, over, room) in &skips {
            let from = from % n;
            if from + over < n {
                edges.push((from, from + over));
                rooms.push(room);
            }
        }
        let alone = laid(&graph(nodes.clone(), &chain), &[], DIRECTIONS[dir], gap);
        let joined = laid(&graph(nodes, &edges), &rooms, DIRECTIONS[dir], gap);
        for (a, b) in alone.places.iter().zip(&joined.places) {
            prop_assert!((a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6, "{:?} became {:?}", alone.places, joined.places);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 300, ..ProptestConfig::default() })]

    #[test]
    fn no_lane_meets_a_shape(
        sizes in proptest::collection::vec((0.2_f64..6.0, 0.2_f64..4.0), 2..24),
        joins in proptest::collection::vec((0_u32..24, 0_u32..24, 0.0_f64..3.0), 0..60),
        dir in 0_usize..4,
        gap in 0.1_f64..3.0,
    ) {
        #[expect(clippy::cast_possible_truncation, reason = "the proptest holds at most 24 shapes")]
        let n = sizes.len() as u32;
        #[expect(clippy::cast_precision_loss, reason = "the proptest holds at most 24 shapes")]
        let nodes = sizes.iter().enumerate().map(|(i, &(w, h))| node(w, h, i as f64, 0.0)).collect();
        let edges: Vec<(u32, u32)> = joins.iter().map(|&(a, b, _)| (a % n, b % n)).collect();
        let rooms: Vec<f64> = joins.iter().map(|join| join.2).collect();
        let g = graph(nodes, &edges);
        let l = laid(&g, &rooms, DIRECTIONS[dir], gap);
        prop_assert_eq!(l.lanes.len(), g.edges.len());
        for lane in &l.lanes {
            for leg in lane.corners.windows(2) {
                prop_assert!(near(leg[0].0, leg[1].0) || near(leg[0].1, leg[1].1), "{:?}", lane);
                for i in 0..g.nodes.len() {
                    prop_assert!(distance(&g, &l, i, leg[0], leg[1]) >= -1e-6, "{:?} meets shape {}: {:?}", lane, i, l.places[i]);
                }
            }
        }
    }
}
