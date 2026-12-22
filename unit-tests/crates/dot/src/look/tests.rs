use std::f64::consts::SQRT_2;

use super::*;
use crate::graph::Graph;
use crate::notes::class::{self, *};
use crate::{Align, Compass, read};

/// A file, read whole: what the graph, its nodes and its edges look like, and what was counted.
struct Drawn {
    graph: GraphLook,
    nodes: Vec<NodeLook>,
    edges: Vec<EdgeLook>,
    notes: Notes,
    source: Graph,
}

impl Drawn {
    fn node(&self, name: &str) -> &NodeLook {
        &self.nodes[self.source.nodes.iter().position(|node| node.name.as_ref() == name).unwrap()]
    }

    fn count(&self, class: &str) -> u64 {
        self.notes.get(class).map_or(0, |noted| noted.count)
    }

    fn cases(&self, class: &str) -> Vec<&str> {
        self.notes.get(class).map(|noted| noted.cases.iter().map(String::as_str).collect()).unwrap_or_default()
    }

    /// The classes that applied.
    fn classes(&self) -> Vec<&str> {
        self.notes.iter().map(|(name, _)| name).collect()
    }
}

fn drawn(text: &str) -> Drawn {
    let source = read(text.as_bytes(), 1 << 30).unwrap_or_else(|error| panic!("{error}"));
    let mut notes = Notes::default();
    let graph = GraphLook::read(&source, &mut notes);
    let placed = graph.layout.is_some();
    let nodes: Vec<_> = source.nodes.iter().map(|node| NodeLook::read(&source, node, placed, &mut notes)).collect();
    let ports: Vec<_> = nodes.iter().map(|node| node.ports().to_vec()).collect();
    let edges = source.edges.iter().map(|edge| EdgeLook::read(&source, edge, &ports, placed, &mut notes)).collect();
    Drawn { graph, nodes, edges, notes, source }
}

fn rgb(colour: &str) -> Rgba {
    Rgba::from_hex(colour).unwrap()
}

#[test]
fn the_kind_of_graph_says_which_ends_are_marked() {
    let marks = |text: &str| drawn(text).edges.iter().map(|edge| (edge.tail.mark, edge.head.mark)).collect::<Vec<_>>();
    assert_eq!(marks("digraph { a -> b }"), [(0, 4)]);
    assert_eq!(marks("graph { a -- b; c -- d [dir=forward]; e -- f [dir=both, arrowtail=odot] }"), [(0, 0), (0, 4), (20, 4)]);
    assert_eq!(marks("digraph { a -> b [dir=back]; a -> b [dir=none]; a -> b [dir=up]; a -> b [style=invis] }"), [(4, 0), (0, 0), (0, 4), (0, 0)]);
    let usual = drawn("digraph { a -> b }");
    let node = usual.node("a");
    assert_eq!((node.outline, node.size, node.fill), (Outline::Ellipse, (0.75, 0.5), None));
    assert_eq!(node.line, Line { colour: Rgba::BLACK, dash: Some(Dash::Solid), weight: 1.0 });
    assert_eq!(node.letters, Letters { font: Font::times(), size: 14.0, colour: Rgba::BLACK });
    assert_eq!((node.label.paragraphs[0].text.as_str(), node.label.paragraphs[0].align), ("a", Align::Centre));
    assert!(usual.edges[0].label.paragraphs.is_empty() && usual.notes.iter().next().is_none());
}

#[test]
fn a_colour_that_is_not_known_leaves_the_usual_one_and_is_counted() {
    let all = drawn(
        r##"graph { c1 [color="#ff000080"] c5 [color=gray] c6 [color="/svg/green"] c8 [colorscheme=oranges9, color=7] c9 [color="red:blue"]
            c10 [color=transparent] c12 [color=nosuchcolour] c13 [colorscheme=svg, color=green, style=filled, fillcolor=what] }"##,
    );
    assert_eq!(all.node("c1").line.colour, Rgba::rgba(255, 0, 0, 128));
    assert_eq!(all.node("c5").line.colour, rgb("#c0c0c0"));
    assert_eq!(all.node("c6").line.colour, rgb("#008000"));
    assert_eq!(all.node("c8").line.colour, Rgba::BLACK);
    assert_eq!(all.node("c9").line.colour, rgb("#ff0000"));
    assert_eq!(all.node("c10").line.dash, None);
    assert_eq!(all.node("c12").line.colour, Rgba::BLACK);
    assert_eq!(all.node("c13").fill, Some(rgb("#008000")), "a fill that is not known is the outline's colour");
    assert_eq!(all.cases(COLOUR_UNKNOWN), ["7", "nosuchcolour", "what"]);
    assert_eq!((all.count(COLOUR_LIST_APPROXIMATED), all.cases(COLOUR_LIST_APPROXIMATED)), (1, vec!["red:blue"]));
}

#[test]
fn a_style_fills_and_weighs_and_dashes() {
    let all = drawn(
        r#"graph { f1 [style=filled] f2 [style=filled, color=blue] f3 [style=filled, color=blue, fillcolor=yellow] f4 [fillcolor=yellow] f5 [style=bold]
            f6 [style=bold, penwidth=0.5] f7 [penwidth=0] f8 [style="dotted, solid"] f9 [shape=box, style="rounded,filled,diagonals"] f10 [style=filled, fillcolor=none]
            f11 [style="filled,invis"] }"#,
    );
    let fill = |name: &str| all.node(name).fill;
    assert_eq!(
        ["f1", "f2", "f3", "f4", "f9", "f10", "f11"].map(fill),
        [Some(rgb("#d3d3d3")), Some(rgb("#0000ff")), Some(rgb("#ffff00")), None, Some(rgb("#d3d3d3")), None, None,]
    );
    assert_eq!(all.node("f3").line.colour, rgb("#0000ff"));
    assert_eq!(["f5", "f6"].map(|name| all.node(name).line.weight), [2.0, 0.5]);
    assert_eq!(["f7", "f8", "f11"].map(|name| all.node(name).line.dash), [None, Some(Dash::Solid), None]);
    assert!(all.node("f9").rounded && all.node("f11").hidden);
    assert_eq!(all.cases(STYLE_UNSUPPORTED), ["diagonals"]);
}

/// Only square corners are rounded.
#[test]
fn a_diamond_keeps_its_corners_and_an_ellipse_has_none() {
    let all = drawn("graph { node [style=rounded]; b [shape=box] i [shape=diamond] e }");
    assert_eq!(["b", "i", "e"].map(|name| all.node(name).rounded), [true, false, false]);
    assert_eq!((all.count(STYLE_UNSUPPORTED), all.cases(STYLE_UNSUPPORTED)), (1, vec!["rounded"]));
}

#[test]
fn a_shape_is_an_outline_and_a_size() {
    let all = drawn(
        "graph { b1 [shape=box] b2 [shape=rect] b3 [shape=rectangle] e1 [shape=oval] ci [shape=circle] cw [shape=circle, width=1]
            cb [shape=circle, width=1, height=2] di [shape=diamond] p1 [shape=plaintext] p2 [shape=none, style=filled] hx [shape=hexagon] dc [shape=doublecircle]
            mr [shape=Mrecord] sq [shape=square, width=2] }",
    );
    for (name, outline, size) in [
        ("b1", Outline::Box, (0.75, 0.5)),
        ("b2", Outline::Box, (0.75, 0.5)),
        ("b3", Outline::Box, (0.75, 0.5)),
        ("e1", Outline::Ellipse, (0.75, 0.5)),
        ("ci", Outline::Ellipse, (0.5, 0.5)),
        ("cw", Outline::Ellipse, (1.0, 1.0)),
        ("cb", Outline::Ellipse, (2.0, 2.0)),
        ("di", Outline::Diamond, (0.75, 0.5)),
        ("hx", Outline::Box, (0.75, 0.5)),
        ("dc", Outline::Ellipse, (0.5, 0.5)),
        ("sq", Outline::Box, (2.0, 2.0)),
    ] {
        assert_eq!((all.node(name).outline, all.node(name).size), (outline, size), "{name}");
    }
    assert_eq!((all.node("p1").line.dash, all.node("p1").fill), (None, None));
    assert_eq!((all.node("p2").line.dash, all.node("p2").fill), (None, Some(rgb("#d3d3d3"))));
    assert!(all.node("mr").rounded);
    assert_eq!(all.cases(SHAPE_APPROXIMATED), ["hexagon", "doublecircle"]);
}

#[test]
fn a_point_is_small_and_black_and_shows_no_label() {
    let all = drawn("graph { p [shape=point, label=x] w [shape=point, width=0.2, color=red] }");
    let point = all.node("p");
    assert_eq!((point.size, point.fill, point.grows()), ((0.05, 0.05), Some(Rgba::BLACK), false));
    assert!(point.label.paragraphs.is_empty());
    assert_eq!((all.node("w").size, all.node("w").fill), ((0.2, 0.2), Some(rgb("#ff0000"))));
}

/// The corners of a label, with the space round it, are inside the outline the node grows to.
#[test]
fn a_round_or_pointed_outline_holds_the_whole_of_its_label() {
    let all = drawn("graph { e [shape=ellipse] i [shape=diamond] }");
    for label in [(1.0, 0.2), (0.3, 2.0), (2.0, 2.0)] {
        let share = |name: &str| {
            let (width, height) = all.node(name).grown(label);
            ((label.0 + 0.22) / width, (label.1 + 0.11) / height)
        };
        let (round, pointed) = (share("e"), share("i"));
        assert!(round.0.hypot(round.1) <= 1.0 + 1e-12, "{label:?}: {round:?}");
        assert!(pointed.0 + pointed.1 <= 1.0 + 1e-12, "{label:?}: {pointed:?}");
    }
}

#[test]
fn a_node_grows_round_its_label_unless_it_keeps_its_size() {
    let all = drawn(
        r#"graph { a b [fixedsize=true, width=0.1] c [fixedsize=shape] d [shape=circle] e [label=""] f [shape=plain] g [fixedsize=maybe]
            h [shape=box] i [shape=diamond] j [shape=diamond, width=9, height=9] }"#,
    );
    let grown = |name: &str| all.node(name).grown((1.0, 0.2));
    let near = |found: (f64, f64), wanted: (f64, f64)| (found.0 - wanted.0).abs() < 1e-12 && (found.1 - wanted.1).abs() < 1e-12;
    assert!(near(grown("h"), (1.22, 0.5)));
    assert!(near(all.node("h").grown((0.1, 0.9)), (0.75, 1.01)));
    assert!(near(grown("b"), (0.1, 0.5)) && !all.node("b").grows());
    assert!(!all.node("c").grows() && !all.node("e").grows());
    assert!(near(grown("d"), (1.22 * SQRT_2, 1.22 * SQRT_2)));
    assert!(near(grown("f"), (1.0, 0.2)), "a plain node is its label");
    assert!(near(grown("i"), (2.44, 0.62)) && near(grown("j"), (9.0, 9.0)));
    assert_eq!(all.cases(VALUE_INVALID), ["fixedsize=maybe"]);
}

#[test]
fn an_end_is_glued_to_a_compass_point_or_the_whole_node() {
    let glued = |all: &Drawn| all.edges.iter().map(|edge| (edge.tail.glue, edge.head.glue)).collect::<Vec<_>>();
    let record = drawn(
        r#"digraph { r [shape=record, label="<f0> left|<f1> mid\ dle|{ a | <p> b }"]; m [shape=Mrecord, label="one"]; r:f1 -> m; r:p:s -> m:n }"#,
    );
    assert_eq!(glued(&record), [(Glue::Whole, Glue::Whole), (Glue::Whole, Glue::Point(Compass::North))]);
    assert_eq!((record.count(PORT_UNSUPPORTED), record.cases(PORT_UNSUPPORTED)), (2, vec!["r:f1", "r:p"]));
    assert_eq!((record.count(LABEL_RECORD_AS_TEXT), record.node("m").label.paragraphs.len()), (2, 1));
    let points = drawn("digraph { a:n -> b:se; a:w -> b:c; a:_ -> b; a -> b:ne }");
    assert_eq!(
        glued(&points),
        [
            (Glue::Point(Compass::North), Glue::Point(Compass::SouthEast)),
            (Glue::Point(Compass::West), Glue::Whole),
            (Glue::Whole, Glue::Whole),
            (Glue::Whole, Glue::Point(Compass::NorthEast)),
        ]
    );
    assert_eq!(points.count(PORT_UNSUPPORTED), 0);
    let own = drawn(r#"digraph { r [shape=record, label="<n> x"]; r:n -> a:n [headport=s]; edge [headport=e]; b -> a; b -> a:w }"#);
    assert_eq!(
        glued(&own),
        [(Glue::Whole, Glue::Point(Compass::South)), (Glue::Whole, Glue::Point(Compass::East)), (Glue::Whole, Glue::Point(Compass::West)),]
    );
    assert_eq!(own.cases(PORT_UNSUPPORTED), ["r:n"]);
}

/// A loop whose two ends name one port and whose path the file does not give is noted, for the drawing moves its end to a side of its own.
#[test]
fn a_loop_at_one_port_with_no_path_is_noted() {
    let loops = drawn("digraph { a:e -> a:e; b:n -> b:n; a:e -> a:w; c -> c:e; d:e -> e:e }");
    assert_eq!((loops.count(LOOP_PORT_MOVED), loops.cases(LOOP_PORT_MOVED)), (2, vec!["a->a", "b->b"]));
    assert_eq!(
        loops.edges.iter().map(EdgeLook::ends_at_one_port).collect::<Vec<_>>(),
        [true, true, false, false, true],
        "the last joins two nodes, so it is no loop"
    );
    let placed = drawn(r#"digraph { graph [bb="0,0,144,108"]; a [pos="72,54"]; a:e -> a:e [pos="e,108,54 108,54 140,80 140,28 108,54"] }"#);
    assert_eq!(placed.count(LOOP_PORT_MOVED), 0, "the path is the file's");
    let unpathed = drawn(r#"digraph { graph [bb="0,0,144,108"]; a [pos="72,54"]; a:e -> a:e }"#);
    assert_eq!(unpathed.count(LOOP_PORT_MOVED), 1, "a layout with no path for this edge");
}

/// The counts.
#[test]
fn a_mark_that_is_only_near_is_counted_and_an_unknown_one_is_the_usual() {
    let all = drawn("digraph { edge [arrowtail=crow]; a -> b [arrowhead=inv]; a -> b [arrowhead=foo]; a -> b [arrowhead=curve] }");
    assert_eq!(all.edges.iter().map(|edge| edge.head.mark).collect::<Vec<_>>(), [27, 4, 0]);
    assert_eq!(all.cases(ARROW_APPROXIMATED), ["inv", "curve"], "a mark that is not drawn is not counted");
    assert_eq!(all.cases(VALUE_INVALID), ["arrowhead=foo"]);
}

#[test]
fn numbers_are_read_raised_to_the_least_and_refused() {
    let all = drawn(
        r#"graph { s1 [fontsize="30pt"] s2 [fontsize=0.5] s3 [fontsize=abc] a [width="1e999"] b [width="2in"] c [width=0, height=-1] d [penwidth=-3] }"#,
    );
    assert_eq!(["s1", "s2", "s3"].map(|name| all.node(name).letters.size), [30.0, 1.0, 14.0]);
    assert_eq!(["a", "b", "c"].map(|name| all.node(name).size), [(0.75, 0.5), (2.0, 0.5), (0.01, 0.02)]);
    assert_eq!(all.node("d").line.dash, None);
    assert_eq!(all.cases(VALUE_INVALID), ["fontsize=abc", "width=1e999"]);
}

#[test]
fn what_is_not_drawn_is_counted_by_its_class() {
    let clusters = drawn("digraph { subgraph cluster_x { label=x; a b } subgraph y { cluster=true; c } subgraph z { rank=same; d } }");
    assert_eq!((clusters.classes(), clusters.count(CLUSTERS_UNFRAMED)), (vec![CLUSTERS_UNFRAMED], 2));
    assert_eq!(clusters.cases(CLUSTERS_UNFRAMED), ["cluster_x", "y"]);
    let other = drawn(r#"digraph { a [tooltip="t", image="/etc/passwd"]; a -> b [weight=5, minlen=2, xlabel="x", headlabel="h"] }"#);
    assert_eq!(other.cases(ATTRIBUTE_UNSUPPORTED), ["tooltip"]);
    assert_eq!(other.cases(EXTERNAL_IGNORED), ["image"]);
    assert_eq!((other.count(LABEL_DROPPED), other.cases(LABEL_DROPPED)), (2, vec!["headlabel", "xlabel"]));
    assert_eq!(other.classes().len(), 3);
    let graph = drawn(
        r#"digraph { label="Title"; labelloc=t; bgcolor=red; size="7,5"; a [label=<<TABLE><TR><TD><IMG SRC="x.png"/></TD></TR></TABLE>>, tooltip=""] }"#,
    );
    assert_eq!(graph.cases(LABEL_DROPPED), ["graph label"]);
    assert_eq!(graph.cases(ATTRIBUTE_UNSUPPORTED), ["bgcolor"]);
    assert_eq!((graph.cases(EXTERNAL_IGNORED), graph.count(LABEL_HTML_AS_TEXT)), (vec!["IMG"], 1));
}

#[test]
fn an_attribute_is_counted_once_for_each_object_that_holds_it() {
    let all = drawn(r#"digraph { node [URL="x"]; a; b [URL="y"]; subgraph s { graph [tooltip=z]; c } }"#);
    assert_eq!((all.count(ATTRIBUTE_UNSUPPORTED), all.cases(ATTRIBUTE_UNSUPPORTED)), (4, vec!["tooltip", "URL"]));
}

#[test]
fn a_layout_is_placed_on_its_page_with_the_space_round_it() {
    let nodes = "graph [bb=\"0,0,144,108\"]; a [pos=\"36,90\", width=1, height=0.5]; b [pos=\"108,18\", width=0.75, height=0.5, shape=box];";
    let all = drawn(&format!("digraph {{ {nodes} a -> b [pos=\"e,99,36.1 45,72 63,60 81,48 92,40\"] }}"));
    let layout = all.graph.layout.as_ref().unwrap();
    let near = |found: (f64, f64), x: f64, y: f64| (found.0 - x).abs() < 1e-6 && (found.1 - y).abs() < 1e-6;
    assert!(near(layout.page_size(), 2.111_111, 1.611_111));
    assert!(near(layout.centre(0).unwrap(), 0.555_556, 1.305_556) && near(layout.centre(1).unwrap(), 1.555_556, 0.305_556));
    let path = all.edges[0].path.as_ref().unwrap();
    assert!(near(layout.on_page(path.begin().unwrap()), 0.680_556, 1.055_556) && near(layout.on_page(path.finish().unwrap()), 1.430_556, 0.556_944));
    assert_eq!((all.node("a").size, all.node("a").grows()), ((1.0, 0.5), false));
    let bad = drawn(&format!(
        "digraph {{ {nodes} a -> b [pos=\"45,72 63,60 81,48 92,40;45,70 60,60 80,50 92,42\"]; a -> b [pos=\"45,72 63,60 81,48 92,40 95,38\"];
            a -> b [pos=\"45,72 63,60 81,48 nan,40\"] }}"
    ));
    assert_eq!(bad.edges.iter().map(|edge| edge.path.is_some()).collect::<Vec<_>>(), [true, false, false]);
    assert_eq!((bad.count(EDGE_PATH_EXTRA), bad.count(EDGE_PATH_INVALID), bad.cases(EDGE_PATH_INVALID)), (1, 2, vec!["a->b"]));
}

#[test]
fn the_space_round_a_layout_is_four_points_or_what_the_file_says() {
    let size = |pad: &str| drawn(&format!("graph {{ bb=\"10,20,82,92\"; {pad} a [pos=\"46,56\"] }}")).graph.layout.unwrap().page_size();
    let near = |found: (f64, f64), x: f64, y: f64| (found.0 - x).abs() < 1e-9 && (found.1 - y).abs() < 1e-9;
    assert!(near(size(""), 80.0 / 72.0, 80.0 / 72.0));
    assert!(near(size("pad=0.5;"), 2.0, 2.0) && near(size("pad=\"0.5, 1\";"), 2.0, 3.0) && near(size("pad=x;"), 80.0 / 72.0, 80.0 / 72.0));
}

#[test]
fn a_layout_is_used_whole_or_not_at_all() {
    let partial = drawn("digraph { graph [bb=\"0,0,144,108\"]; a [pos=\"36,90\"]; b }");
    assert!(partial.graph.layout.is_none());
    assert_eq!((partial.classes(), partial.cases(LAYOUT_PARTIAL)), (vec![LAYOUT_PARTIAL], vec!["b"]));
    let unboxed = drawn("digraph { a [pos=\"36,90\"]; b; a -> b [pos=\"x\"] }");
    assert!(unboxed.graph.layout.is_none() && unboxed.notes.iter().next().is_none(), "without a box no place says anything");
    let turned = drawn("digraph { bb=\"144,0,0,108\"; a [pos=\"1,1\"] }");
    assert!(turned.graph.layout.is_none());
    assert_eq!(turned.cases(VALUE_INVALID), ["bb=144,0,0,108"]);
}

/// The settings.
#[test]
fn a_graph_says_how_it_is_laid_out() {
    let graph = drawn("digraph { rankdir=LR; nodesep=0.4; ranksep=\"1 equally\"; a -> b -> c }").graph;
    assert_eq!((graph.direction, graph.gaps, graph.routes), (Direction::LeftToRight, (0.4, 1.0), Routes::Curved));
    let usual = drawn("digraph { a }").graph;
    assert_eq!((usual.direction, usual.gaps), (Direction::TopToBottom, (0.25, 0.5)));
    let routes = |text: &str| drawn(&format!("digraph {{ splines={text}; a }}")).graph.routes;
    for (text, wanted) in [
        ("true", Routes::Curved),
        ("spline", Routes::Curved),
        ("curved", Routes::Curved),
        ("compound", Routes::Curved),
        ("false", Routes::Straight),
        ("line", Routes::Straight),
        ("polyline", Routes::Polyline),
        ("ortho", Routes::RightAngle),
        ("none", Routes::Hidden),
        ("\"\"", Routes::Hidden),
        ("what", Routes::Curved),
    ] {
        assert_eq!(routes(text), wanted, "{text}");
    }
    assert_eq!(drawn("digraph { nodesep=0; rankdir=XX; a }").graph.gaps.0, 0.02);
}

#[test]
fn every_class_the_looks_count_is_in_the_list_of_classes() {
    for name in [SHAPE_APPROXIMATED, ATTRIBUTE_UNSUPPORTED, LABEL_CUT, LAYOUT_REFUSED] {
        assert!(class::ALL.contains(&name));
    }
}

#[test]
fn a_node_name_keeps_its_characters_for_its_links_and_leaves_out_what_turns_text_round_in_its_label() {
    let all = drawn("digraph { \"a\u{202e}\" -> \"b\u{2066}\"; }");
    assert_eq!(
        all.source.nodes.iter().map(|node| node.name.as_ref()).collect::<Vec<_>>(),
        ["a\u{202e}", "b\u{2066}"],
        "the names are the ids that link the edge's ends"
    );
    assert_eq!(all.edges.len(), 1);
    let text = |name: &str| all.node(name).label.paragraphs.iter().map(|p| p.text.as_str()).collect::<Vec<_>>();
    assert_eq!(text("a\u{202e}"), ["a"]);
    assert_eq!(text("b\u{2066}"), ["b"]);
}
