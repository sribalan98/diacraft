//! Where the two ends of a DOT loop stand when the file gives it no path, and what a loop at one port tells the person: a loop has two sides of its node, whichever of its ends names
//! a port, and when both name one port the end takes a side of its own.

use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;
use crate::support::opened::{Opened, assert_near};

/// The sides of a node, in the order a loop's begin takes them.
const RIGHT: usize = 0;
const TOP: usize = 1;
const LEFT: usize = 2;
const BOTTOM: usize = 3;

fn open(text: &str) -> Opened {
    Opened::file("graph.gv", text.as_bytes())
}

/// The side of node `node` that each end of connector `id` is at the middle of, `None` for a place that is no side's middle.
fn sides(o: &Opened, node: &str, id: u32) -> [Option<usize>; 2] {
    let [left, bottom, right, top] = o.bounds(o.node(node));
    let middles = [(right, (bottom + top) / 2.0), ((left + right) / 2.0, top), (left, (bottom + top) / 2.0), ((left + right) / 2.0, bottom)];
    [["BeginX", "BeginY"], ["EndX", "EndY"]].map(|cells| {
        let at = (o.num(id, cells[0]), o.num(id, cells[1]));
        middles.iter().position(|side| (side.0 - at.0).hypot(side.1 - at.1) < 1e-6)
    })
}

/// The sides of the first connector of `text`, which holds a loop at the node called `node`.
fn loop_sides(text: &str, node: &str) -> [Option<usize>; 2] {
    let o = open(text);
    sides(&o, node, o.connectors()[0])
}

/// How many line ends the picture of the drawing leaves off for want of a direction.
fn arrowheads_left_off(o: &mut Opened) -> u64 {
    let dir = Dir::new();
    let answer = run(&mut o.s, "file.export", json!({"path": dir.path("loop.png")}));
    answer["skipped"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|skipped| skipped["kind"] == "LineEndNoDirection")
        .map(|skipped| skipped["count"].as_u64().unwrap())
        .sum()
}

#[test]
fn a_lone_loop_from_the_node_to_its_east_port_leaves_by_the_top() {
    assert_eq!(loop_sides("digraph { c -> c:e }", "c"), [Some(TOP), Some(RIGHT)]);
}

#[test]
fn a_lone_loop_from_its_north_port_to_the_node_returns_on_the_right() {
    assert_eq!(loop_sides("digraph { c:n -> c }", "c"), [Some(TOP), Some(RIGHT)]);
}

#[test]
fn a_lone_loop_with_a_port_on_one_end_has_two_sides_whichever_port_it_is() {
    for (text, wanted) in [
        ("digraph { c -> c }", [RIGHT, TOP]),
        ("digraph { c:e -> c }", [RIGHT, TOP]),
        ("digraph { c -> c:n }", [RIGHT, TOP]),
        ("digraph { c:s -> c }", [BOTTOM, TOP]),
        ("digraph { c -> c:s }", [RIGHT, BOTTOM]),
        ("digraph { c:w -> c }", [LEFT, TOP]),
        ("digraph { c -> c:w }", [RIGHT, LEFT]),
    ] {
        assert_eq!(loop_sides(text, "c"), wanted.map(Some), "{text}");
    }
}

#[test]
fn a_lone_loop_at_a_corner_port_leaves_the_sides_to_the_other_end() {
    for (text, other) in [("digraph { c:ne -> c }", [None, Some(TOP)]), ("digraph { c -> c:se }", [Some(RIGHT), None])] {
        assert_eq!(loop_sides(text, "c"), other, "{text}");
    }
}

#[test]
fn a_lone_loop_with_a_port_on_one_end_keeps_its_arrowhead() {
    for text in ["digraph { c -> c:e }", "digraph { c:n -> c }"] {
        let mut o = open(text);
        assert_eq!(arrowheads_left_off(&mut o), 0, "{text}");
    }
}

#[test]
fn a_loop_with_other_edges_still_goes_round_by_the_ports_it_names() {
    let o = open("digraph { x -> c; c -> c:e; c:n -> c }");
    let loops = &o.connectors()[1..];
    assert_eq!(sides(&o, "c", loops[0]), [Some(TOP), Some(RIGHT)]);
    assert_eq!(sides(&o, "c", loops[1]), [Some(TOP), Some(RIGHT)]);
}

#[test]
fn a_loop_from_the_east_port_to_the_same_port_returns_at_the_top() {
    let o = open("digraph { a:e -> a:e }");
    let id = o.connectors()[0];
    assert_eq!(sides(&o, "a", id), [Some(RIGHT), Some(TOP)]);
    let a = o.node("a");
    // The begin is glued to the east point, the end to the top one: each at a connection point of its node.
    assert_eq!(o.glue(), [(id, "BeginX".to_owned(), a, 103), (id, "EndX".to_owned(), a, 100)]);
    assert_eq!(o.num(id, "EndArrow"), 4.0);
}

#[test]
fn a_loop_from_the_north_port_to_the_same_port_returns_on_the_right() {
    assert_eq!(loop_sides("digraph { a:n -> a:n }", "a"), [Some(TOP), Some(RIGHT)]);
}

#[test]
fn a_loop_from_any_side_port_to_the_same_port_returns_at_the_next_free_side() {
    for (text, wanted) in [("digraph { a:s -> a:s }", [BOTTOM, TOP]), ("digraph { a:w -> a:w }", [LEFT, TOP])] {
        assert_eq!(loop_sides(text, "a"), wanted.map(Some), "{text}");
    }
}

#[test]
fn a_loop_from_a_corner_port_to_the_same_port_returns_at_the_top() {
    let o = open("digraph { a:ne -> a:ne }");
    let id = o.connectors()[0];
    let [left, bottom, right, top] = o.bounds(o.node("a"));
    assert_near("BeginX", o.num(id, "BeginX"), right);
    assert_near("BeginY", o.num(id, "BeginY"), top);
    assert_eq!(sides(&o, "a", id), [None, Some(TOP)]);
    assert!(left < right && bottom < top);
}

#[test]
fn a_loop_from_a_port_to_the_same_port_keeps_its_arrowhead() {
    for text in ["digraph { a:e -> a:e }", "digraph { a:n -> a:n }"] {
        let mut o = open(text);
        assert_eq!(arrowheads_left_off(&mut o), 0, "{text}");
    }
}

#[test]
fn a_loop_from_a_port_to_the_same_port_in_a_graph_with_other_edges_has_the_same_sides() {
    let o = open("digraph { x -> a; a:e -> a:e }");
    assert_eq!(sides(&o, "a", o.connectors()[1]), [Some(RIGHT), Some(TOP)]);
}

#[test]
fn the_card_says_that_the_end_of_a_loop_at_one_port_was_moved() {
    let o = open("digraph { a:e -> a:e; b:n -> b:n; c:e -> c:n; d -> d:e }");
    assert_eq!(o.count("dot_loop_port_moved"), 2);
    assert_eq!(o.cases("dot_loop_port_moved"), ["a->a", "b->b"]);
}

#[test]
fn a_loop_whose_ports_differ_or_whose_path_the_file_gives_is_not_noted() {
    let o = open("digraph { a:n -> a:s; a:e -> a:w }");
    assert_eq!(o.count("dot_loop_port_moved"), 0);
    let placed = open(
        "digraph { graph [bb=\"0,0,144,108\"]; a [pos=\"72,54\", width=1, height=0.5]; a:e -> a:e [pos=\"e,108,54 108,54 140,80 140,28 108,54\"]; }",
    );
    assert_eq!(placed.count("dot_loop_port_moved"), 0);
}
