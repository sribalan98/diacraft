//! A connector that passes a rank of a layout goes along the lane the layout kept for it, and its label stands clear of the node there: a DOT file with no layout, and Re-Layout Page. A
//! straight connector bends at its lane where DOT's `splines=polyline` asks for it, and stays one straight piece through the node with `line`, `false` and in Re-Layout Page.

use serde_json::json;

use super::{box_of, drawn, enters, label_box, number_or_zero, overlap};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::io::formats::dotfile::dot_open::open_graph;
use crate::{blank_session, run};

/// The two graphs of the tests: a line past a rank (`a -> c`), and a state machine whose `reset and clear` passes `running`.
const PAST: &str = "digraph { a -> b -> c; a -> c [label=\"past b\"] }";
const STATES: &str = "digraph machine { rankdir=LR; node [shape=circle]; start [shape=point]; start -> idle; idle -> running [label=\"start pressed\"]; \
                      running -> idle [label=\"stop\"]; running -> running [label=\"tick\"]; running -> paused [label=\"pause\"]; \
                      paused -> running [label=\"resume\"]; paused -> idle [label=\"reset and clear\"] }";

/// How the edges are drawn, as `splines` says, and as the drawing holds them.
const SPLINES: [&str; 3] = ["ortho", "true", "polyline"];

/// The graph `source` with `splines` set, opened.
fn opened(source: &str, splines: &str) -> diacraft_engine::Session {
    let with = source.replacen('{', &format!("{{ splines={splines};"), 1);
    open_graph(&with)
}

/// The connector of edge `edge` (counted from 0) of a graph of `nodes` nodes: the nodes are the first shapes, the edges after them.
fn edge(nodes: u32, edge: u32) -> u32 {
    nodes + 1 + edge
}

#[test]
fn a_dot_edge_past_a_rank_goes_beside_the_node_there_and_its_label_does_too() {
    for splines in SPLINES {
        let s = opened(PAST, splines);
        let d = doc(&s);
        let (b, past) = (2, edge(3, 2));
        let path = drawn(d, past);
        assert!(enters(&path, box_of(d, b)).is_none(), "{splines}: the edge goes through b: {path:?}");
        assert!(!overlap(label_box(d, past), box_of(d, b)), "{splines}: the label stands on b");
    }
}

#[test]
fn a_dot_line_stays_one_straight_piece_through_the_node_in_between() {
    for splines in ["line", "false"] {
        let s = opened(PAST, splines);
        let d = doc(&s);
        let path = drawn(d, edge(3, 2));
        assert_eq!(path.len(), 2, "{splines}: {path:?}");
    }
}

/// A polyline past b keeps clear of it: straight where the layout put b beside its line, else bent at its lane and set to reroute as needed.
#[test]
fn a_dot_polyline_keeps_clear_of_the_node_and_one_that_bends_is_set_to_reroute_as_needed() {
    for source in [PAST, STATES] {
        let s = opened(source, "polyline");
        let d = doc(&s);
        let (node, past) = if source == PAST { (2, edge(3, 2)) } else { (3, edge(4, 6)) };
        let path = drawn(d, past);
        assert!(enters(&path, box_of(d, node)).is_none(), "{path:?}");
        if path.len() > 2 {
            assert_eq!(number_or_zero(d, past, "ConFixedCode"), 1.0, "{path:?}");
        }
    }
}

#[test]
fn the_state_machine_edge_back_to_idle_passes_running_and_its_label_stands_clear_of_it() {
    // start, idle, running, paused; the seventh edge is `reset and clear`.
    for splines in SPLINES {
        let s = opened(STATES, splines);
        let d = doc(&s);
        let (running, reset) = (3, edge(4, 6));
        assert!(enters(&drawn(d, reset), box_of(d, running)).is_none(), "{splines}: reset and clear goes through running");
        assert!(!overlap(label_box(d, reset), box_of(d, running)), "{splines}: its label stands on running");
    }
}

/// Three boxes joined a to b, b to c and a to c, with a label on a to c, laid out down the page by Re-Layout Page with the connector style and appearance asked.
fn relaid(connector_style: &str, appearance: &str) -> (diacraft_engine::Session, [u32; 3], u32) {
    let mut s = blank_session();
    let boxes = [1.0, 4.0, 7.0].map(|x| drop_shape(&mut s, "legacy.rectangle", x, 4.0));
    let join =
        |s: &mut diacraft_engine::Session, from: u32, to: u32| id_of(&run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}})));
    join(&mut s, boxes[0], boxes[1]);
    join(&mut s, boxes[1], boxes[2]);
    let past = join(&mut s, boxes[0], boxes[2]);
    run(&mut s, "shape.set_text", json!({"id": past, "text": "past b"}));
    run(
        &mut s,
        "page.relayout",
        json!({"style": "flowchart", "direction": "top_to_bottom", "connector_style": connector_style, "appearance": appearance, "apply_routing": true}),
    );
    (s, boxes, past)
}

#[test]
fn re_layout_page_sends_a_right_angle_or_curved_connector_past_a_rank_beside_the_shape_there() {
    for (style, appearance) in [("right_angle", "straight"), ("right_angle", "curved")] {
        let (s, boxes, past) = relaid(style, appearance);
        let d = doc(&s);
        let path = drawn(d, past);
        assert!(enters(&path, box_of(d, boxes[1])).is_none(), "{style} {appearance}: through the middle box: {path:?}");
        assert!(!overlap(label_box(d, past), box_of(d, boxes[1])), "{style} {appearance}: the label stands on the middle box");
    }
}

/// The straight case of Re-Layout Page is one choice (`relayout::STRAIGHT_BENDS_AT_LANES`): one straight piece through the middle box, set as it was, or bent at the lane beside it
/// and set to reroute as needed.
#[test]
fn re_layout_page_keeps_a_straight_connector_past_a_rank_as_its_one_choice_says() {
    let (s, boxes, past) = relaid("straight", "straight");
    let d = doc(&s);
    let path = drawn(d, past);
    if diacraft_engine::draw::relayout::STRAIGHT_BENDS_AT_LANES {
        assert!(enters(&path, box_of(d, boxes[1])).is_none(), "{path:?}");
        assert_eq!(number_or_zero(d, past, "ConFixedCode"), 1.0);
    } else {
        assert_eq!(path.len(), 2, "one straight piece, through the middle box where the layout put it in the way: {path:?}");
        assert_eq!(number_or_zero(d, past, "ConFixedCode"), 0.0);
    }
}

/// A column of three boxes of 1 by 0.75 in at (5.5, 5.5), (5.5, 4.25) and (5.5, 3), joined A to B, B to C and A to C, laid out down the page with right-angle connectors, straight or
/// curved: the connector from A to C goes round B and is left free to reroute, and its route is printed to be set beside a reading of the same drawing.
#[test]
fn a_right_angle_connector_past_the_middle_of_a_column_of_three_goes_round_it() {
    for appearance in ["straight", "curved"] {
        let mut s = blank_session();
        let boxes = [5.5, 4.25, 3.0].map(|y| {
            let id = drop_shape(&mut s, "legacy.rectangle", 5.5, y);
            run(&mut s, "shape.resize", json!({"id": id, "x": 5.0, "y": y - 0.375, "width": 1.0, "height": 0.75}));
            id
        });
        let join =
            |s: &mut diacraft_engine::Session, from: u32, to: u32| id_of(&run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}})));
        join(&mut s, boxes[0], boxes[1]);
        join(&mut s, boxes[1], boxes[2]);
        let past = join(&mut s, boxes[0], boxes[2]);
        run(
            &mut s,
            "page.relayout",
            json!({"style": "flowchart", "direction": "top_to_bottom", "connector_style": "right_angle", "appearance": appearance, "apply_routing": true}),
        );
        let d = doc(&s);
        let path = drawn(d, past);
        let places: Vec<[f64; 4]> = boxes.iter().map(|&id| box_of(d, id)).collect();
        let cells = ["ConFixedCode", "ShapeRouteStyle"].map(|cell| number_or_zero(d, past, cell));
        eprintln!("{appearance}: boxes {places:?}\nroute from A to C {:?}\nConFixedCode, ShapeRouteStyle {cells:?}", route(d, past));
        assert!(enters(&path, places[1]).is_none(), "{appearance}: {path:?}");
        assert_eq!(cells[0], 0.0, "{appearance}: the layout leaves it free to reroute");
    }
}
