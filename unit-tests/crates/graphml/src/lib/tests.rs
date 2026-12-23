//! The reader held to the limits and the hostile files of the specification. What a file becomes is held by the engine's tests.

use std::fmt::Write as _;

use super::notes::class;
use super::*;

const HEAD: &str =
    r#"<?xml version="1.0" encoding="UTF-8"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml">"#;

/// More than any file here needs.
const ROOM: usize = 2 << 30;

fn file(body: &str) -> Result<Drawing, Error> {
    read(format!("{HEAD}{body}</graphml>").as_bytes(), ROOM)
}

fn graph(body: &str) -> Result<Drawing, Error> {
    read(graph_text(body).as_bytes(), ROOM)
}

/// A file of one graph that holds `body`, with the keys of a node's look, of an edge's, and of a text of every element.
fn graph_text(body: &str) -> String {
    format!(
        r#"{HEAD}<key id="ng" for="node" yfiles.type="nodegraphics"/><key id="eg" for="edge" yfiles.type="edgegraphics"/><key id="s" for="all" attr.name="s"/><graph edgedefault="directed">{body}</graph></graphml>"#
    )
}

#[track_caller]
fn too_large(found: Result<Drawing, Error>, words: &str) {
    let error = found.err().unwrap_or_else(|| panic!("the file is read"));
    assert_eq!(error.kind, ErrorKind::TooLarge, "{error}");
    assert!(error.words.contains(words), "{error}");
}

fn many(count: usize, one: impl Fn(usize) -> String) -> String {
    (0..count).map(one).collect()
}

fn nested(levels: usize) -> String {
    let open = many(levels, |at| format!(r#"<node id="n{at}"><graph edgedefault="directed">"#));
    format!("{open}<node id=\"last\"/>{}", "</graph></node>".repeat(levels))
}

#[test]
fn graphs_inside_graphs_open_to_a_level_and_are_refused_past_it() {
    let found = graph(&nested(16)).unwrap();
    assert_eq!(found.graphs[0].nodes.len(), 17);
    assert_eq!(found.notes.get(class::NESTING_UNFRAMED).unwrap().count, 16);
    too_large(graph(&nested(33)), "levels of graphs inside each other");
    too_large(graph(&nested(300)), "levels");
    too_large(graph(&format!("<node id=\"a\">{}{}</node>", "<port name=\"p\">".repeat(5_000), "</port>".repeat(5_000))), "levels of elements");
}

#[test]
fn counts_open_to_their_limit_and_are_refused_past_it() {
    let nodes = |count| many(count, |at| format!("<node id=\"n{at}\"/>"));
    assert_eq!(graph(&nodes(MAX_NODES)).unwrap().graphs[0].nodes.len(), MAX_NODES);
    too_large(graph(&nodes(MAX_NODES + 1)), "nodes");
    too_large(graph(&nodes(100_001)), "nodes");
    let edges = |count| format!("<node id=\"a\"/><node id=\"b\"/>{}", r#"<edge source="a" target="b"/>"#.repeat(count));
    assert_eq!(graph(&edges(MAX_EDGES)).unwrap().graphs[0].edges.len(), MAX_EDGES);
    too_large(graph(&edges(MAX_EDGES + 1)), "edges");
    let keys = |count| format!("{}<graph/>", many(count, |at| format!("<key id=\"k{at}\"/>")));
    assert!(file(&keys(2_048)).is_ok());
    too_large(file(&keys(65_537)), "keys");
    assert_eq!(file(&"<graph/>".repeat(MAX_GRAPHS)).unwrap().graphs.len(), MAX_GRAPHS);
    too_large(file(&"<graph/>".repeat(1_025)), "graphs");
}

#[test]
fn a_long_value_and_a_long_label_are_cut_and_counted() {
    let long = "\u{e9}".repeat(750_000);
    let found = graph(&format!(
        r#"<node id="a"><data key="s">{long}</data><data key="ng"><y:ShapeNode><y:NodeLabel>{long}</y:NodeLabel><y:Shape type="ellipse"/></y:ShapeNode></data></node>"#
    ))
    .unwrap();
    let node = &found.graphs[0].nodes[0];
    let Value::Text(text) = &node.values[0].value else { panic!("{:?}", node.values) };
    assert!((64 << 10..=MAX_VALUE_BYTES).contains(&text.len()) && text.len() > MAX_VALUE_BYTES - 4);
    assert_eq!(node.label.as_ref().unwrap().lines[0].chars().count(), MAX_LABEL_CHARS);
    for class in [class::DATA_CUT, class::LABEL_CUT] {
        assert_eq!(found.notes.get(class).unwrap().count, 1, "{class}");
    }
}

/// The texts of the defaults are counted for every node before any is held.
#[test]
fn defaults_are_paid_for_by_every_node_that_takes_them() {
    let keys = many(2, |at| format!(r#"<key id="k{at}" for="node"><default>{}</default></key>"#, "x".repeat(65_000)));
    let nodes = many(MAX_NODES, |at| format!("<node id=\"n{at}\"/>"));
    too_large(file(&format!("{keys}<graph>{nodes}</graph>")), "bytes of text");
    let keys = many(64, |at| format!(r#"<key id="k{at}" for="node"><default>1</default></key>"#));
    too_large(file(&format!("{keys}<graph>{nodes}</graph>")), "data values");
}

#[test]
fn a_shape_holds_so_many_values_and_the_rest_are_counted() {
    let keys = many(600, |at| format!(r#"<key id="k{at}" for="node"><default>{at}</default></key>"#));
    let found = file(&format!("{keys}<graph><node id=\"a\"/></graph>")).unwrap();
    assert_eq!(found.graphs[0].nodes[0].values.len(), MAX_ROWS);
    assert_eq!(found.notes.get(class::DATA_CUT).unwrap().count, 88);
}

#[test]
fn a_path_with_too_many_points_is_left_out_and_the_edge_is_kept() {
    let path = |count: usize| {
        let points = r#"<y:Point x="1" y="2"/>"#.repeat(count);
        graph(&format!(
            r#"<node id="a"/><edge source="a" target="a"><data key="eg"><y:PolyLineEdge><y:Path>{points}</y:Path></y:PolyLineEdge></data></edge>"#
        ))
        .unwrap()
    };
    let held = path(10_000);
    let look = held.graphs[0].edges[0].look.as_ref().unwrap();
    assert_eq!(look.path.as_ref().unwrap().points.len(), 10_000);
    let left = path(MAX_POINTS_EACH + 1);
    assert!(left.graphs[0].edges[0].look.as_ref().unwrap().path.is_none());
    assert_eq!(left.notes.get(class::VALUE_INVALID).unwrap().cases, ["Path=16385 points"]);
}

/// A file of the drawing program with as many nodes and edges as are read, each with a look of the usual size.
#[test]
fn as_many_nodes_and_edges_as_are_read_open_together_with_their_looks() {
    let mut body = String::new();
    for at in 0..MAX_NODES {
        write!(
            body,
            r##"<node id="n{at}"><data key="ng"><y:ShapeNode><y:Geometry height="30.0" width="30.0" x="{at}" y="0.0"/><y:Fill color="#FFCC00" transparent="false"/><y:BorderStyle color="#000000" raised="false" type="line" width="1.0"/><y:NodeLabel alignment="center" autoSizePolicy="content" fontFamily="Dialog" fontSize="12" fontStyle="plain" hasBackgroundColor="false" hasLineColor="false" height="18.7" horizontalTextPosition="center" iconTextGap="4" modelName="custom" textColor="#000000" verticalTextPosition="bottom" visible="true" width="20.0" x="5.0" y="5.6">n{at}<y:LabelModel><y:SmartNodeLabelModel distance="4.0"/></y:LabelModel><y:ModelParameter><y:SmartNodeLabelModelParameter labelRatioX="0.0" labelRatioY="0.0" nodeRatioX="0.0" nodeRatioY="0.0" offsetX="0.0" offsetY="0.0" upX="0.0" upY="-1.0"/></y:ModelParameter></y:NodeLabel><y:Shape type="rectangle"/></y:ShapeNode></data></node>"##
        )
        .unwrap();
    }
    for at in 0..MAX_EDGES {
        let (source, target) = (at % MAX_NODES, (at * 7 + 1) % MAX_NODES);
        write!(
            body,
            r##"<edge id="e{at}" source="n{source}" target="n{target}"><data key="eg"><y:PolyLineEdge><y:Path sx="0.0" sy="0.0" tx="0.0" ty="0.0"><y:Point x="1.0" y="2.0"/></y:Path><y:LineStyle color="#000000" type="line" width="1.0"/><y:Arrows source="none" target="standard"/><y:BendStyle smoothed="false"/></y:PolyLineEdge></data></edge>"##
        )
        .unwrap();
    }
    assert!(body.len() < MAX_FILE_BYTES, "{}", body.len());
    let found = graph(&body).unwrap();
    assert_eq!((found.graphs[0].nodes.len(), found.graphs[0].edges.len()), (MAX_NODES, MAX_EDGES));
    assert_eq!(found.notes.iter().count(), 0);
}

#[test]
fn a_file_the_memory_cannot_hold_is_refused_for_memory() {
    let body = many(1_000, |at| format!("<node id=\"n{at}\"/>"));
    let bytes = format!("{HEAD}<graph>{body}</graph></graphml>");
    for room in [0, bytes.len(), bytes.len() * 5, 1 << 20] {
        assert_eq!(read(bytes.as_bytes(), room).unwrap_err().kind, ErrorKind::OutOfMemory, "{room}");
    }
    assert!(read(bytes.as_bytes(), 8 << 20).is_ok());
    too_large(read(&vec![b' '; MAX_FILE_BYTES + 1], ROOM), "bytes");
}

/// In the reader's own words.
#[test]
fn a_refusal_says_what_is_wrong_and_where() {
    let kind = |text: &str| read(text.as_bytes(), ROOM).map(|_| ()).unwrap_err();
    for text in ["<svg/>", "<graphml xmlns=\"urn:other\"/>", "<x:graphml xmlns:x=\"http://www.yworks.com/xml/graphml\"/>", "<graphml/>"] {
        assert_eq!(kind(text).kind, ErrorKind::NotGraphml, "{text}");
    }
    let error = kind("<graphml>\n <graph><node id=\"a\">\n</graphml>");
    assert_eq!(error.kind, ErrorKind::Damaged);
    assert!(error.words.contains("line 3"), "{error}");
    let error = kind("<!DOCTYPE graphml [<!ENTITY a \"b\">]><graphml/>");
    assert!(error.kind == ErrorKind::Damaged && error.words.contains("refused"), "{error}");
}

/// The namespace says what an element is, whatever its prefix, and the three that a root may be in are the same.
#[test]
fn a_prefix_means_what_is_declared_round_it() {
    let look = r#"<L:ShapeNode><L:Geometry x="1" y="2" width="3" height="4"/><y:Geometry x="9" y="9" width="9" height="9"/><L:Shape type="ellipse"/></L:ShapeNode>"#;
    for (space, prefix) in [
        ("http://graphml.graphdrawing.org/xmlns", "g:"),
        ("http://graphml.graphdrawing.org/xmlns/graphml", "g:"),
        ("http://graphml.graphdrawing.org/xmlns", ""),
    ] {
        let colon = if prefix.is_empty() { "" } else { ":" };
        let name = prefix.trim_end_matches(':');
        let p = prefix;
        let text = format!(
            r#"<{p}graphml xmlns{colon}{name}="{space}" xmlns:y="urn:other"><{p}key id="n" for="node" yfiles.type="nodegraphics"/><{p}graph><{p}node id="a"><{p}data key="n" xmlns:L="http://www.yworks.com/xml/graphml">{look}</{p}data></{p}node><y:node id="b"/></{p}graph></{p}graphml>"#
        );
        let found = read(text.as_bytes(), ROOM).unwrap();
        let [node] = &found.graphs[0].nodes[..] else { panic!("one node: {found:?}") };
        let geometry = node.look.unwrap().geometry.unwrap();
        assert_eq!((geometry.x, geometry.y, geometry.width, geometry.height), (1.0, 2.0, 3.0, 4.0));
        assert_eq!(found.notes.iter().count(), 0, "{:?}", found.notes);
    }
}

/// `declaring` looks called `name` that each declare a prefix of their own, and after them `asking` names with that prefix, which nothing round them binds. The
/// prefix is too long for a scope to keep what it is bound to, so that each name is looked up.
fn crowd(name: &str, declaring: usize, asking: usize) -> String {
    let prefix = "p".repeat(65);
    let declares = format!(r#"<{prefix}:{name} xmlns:{prefix}="http://www.yworks.com/xml/graphml" x="1" y="2"/>"#);
    format!("{}{}", declares.repeat(declaring), format!("<{prefix}:b/>").repeat(asking))
}

/// What the file `text` holds, and the steps it takes to find the namespace of each of its names.
#[track_caller]
fn read_and_steps(text: &str) -> (Drawing, u64) {
    let found = read(text.as_bytes(), ROOM).unwrap_or_else(|error| panic!("{error}"));
    let limits = XmlLimits { max_depth: MAX_XML_DEPTH, max_nodes: MAX_XML_ITEMS, max_attr_bytes: MAX_ATTRIBUTE_BYTES };
    let (tree, _) = parse_measured(text.as_bytes(), &limits, &mut Work::default()).unwrap();
    let root = At::root(&tree).unwrap();
    super::graph::read(&root, &mut Budget::new(ROOM), &mut Notes::default()).unwrap();
    (found, root.steps())
}

/// A name whose prefix many elements beside it declare is looked up within a limit: each of 20,000 names was asked for its prefix among 20,000 open elements
/// that declare it (a prefix too long for the answer to be kept), 400 million steps for a file of 5 MB. An element that is passed is open no longer, so the
/// file is one of 40,000 elements whose first look is the node's: it takes 1 step, and may take one for each of its elements.
#[test]
fn a_prefix_that_many_elements_beside_it_declare_is_looked_up_within_a_limit() {
    let prefix = "p".repeat(65);
    let declaring = many(20_000, |_| format!(r#"<{prefix}:a xmlns:{prefix}="http://www.yworks.com/xml/graphml"/>"#));
    let asking = many(20_000, |_| format!("<{prefix}:b/>"));
    let body = format!(r#"<node id="n"><data key="ng">{declaring}{asking}</data></node>"#);
    let found = graph(&body).unwrap();
    let [node] = &found.graphs[0].nodes[..] else { panic!("one node: {}", found.graphs[0].nodes.len()) };
    // The first look is an element that says nothing of the node but that it has a look.
    let look = node.look.unwrap();
    assert_eq!((look.geometry, look.outline, look.fill), (None, Outline::Box, None));
    assert_eq!(found.notes.get(class::SHAPE_APPROXIMATED).unwrap().cases, ["a"]);
    let (again, steps) = read_and_steps(&graph_text(&body));
    assert_eq!(again, found);
    assert!(steps <= 40_000, "{steps} steps for 40,000 elements");
}

/// Wherever a file holds looks beside each other, the names of all of them take a few steps each. Each of these files has 12,000 elements that declare a prefix
/// and 12,000 names that ask for it, and none is refused.
#[test]
fn elements_beside_each_other_take_a_few_steps_each_wherever_a_file_holds_them() {
    const EACH: usize = 12_000;
    let crowd = |name: &str| crowd(name, EACH, EACH);
    let node = |look: &str| graph_text(&format!(r#"<node id="n"><data key="ng">{look}</data></node>"#));
    let edge = |look: &str| graph_text(&format!(r#"<node id="n"/><edge source="n" target="n"><data key="eg">{look}</data></edge>"#));
    let a = crowd("a");
    let files = [
        ("in the look of a node", node(&format!("<y:ShapeNode>{a}</y:ShapeNode>"))),
        ("the labels of a node", node(&format!("<y:ShapeNode>{}</y:ShapeNode>", crowd("NodeLabel")))),
        ("before the looks of a proxy", node(&format!("<y:ProxyAutoBoundsNode>{a}<y:Realizers/></y:ProxyAutoBoundsNode>"))),
        ("the looks of a proxy", node(&format!("<y:ProxyAutoBoundsNode><y:Realizers>{a}</y:Realizers></y:ProxyAutoBoundsNode>"))),
        (
            "the looks of a closed group",
            node(&format!(
                r#"<y:ProxyAutoBoundsNode><y:Realizers><y:GroupNode><y:State closed="true"/></y:GroupNode>{a}</y:Realizers></y:ProxyAutoBoundsNode>"#
            )),
        ),
        ("before the state of a group", node(&format!(r#"<y:GroupNode>{a}<y:State closed="true"/></y:GroupNode>"#))),
        ("in the look of an edge", edge(&format!("<y:PolyLineEdge>{a}</y:PolyLineEdge>"))),
        ("the labels of an edge", edge(&format!("<y:PolyLineEdge>{}</y:PolyLineEdge>", crowd("EdgeLabel")))),
        ("the points of an edge", edge(&format!("<y:PolyLineEdge><y:Path>{}</y:Path></y:PolyLineEdge>", crowd("Point")))),
        ("the lists of pictures", format!(r#"{HEAD}<key id="r" yfiles.type="resources"/><graph/><data key="r">{a}</data></graphml>"#)),
        (
            "the pictures of a list",
            format!(r#"{HEAD}<key id="r" yfiles.type="resources"/><graph/><data key="r"><y:Resources>{a}</y:Resources></data></graphml>"#),
        ),
    ];
    let refused: Vec<(&str, String)> =
        files.iter().filter_map(|(place, text)| read(text.as_bytes(), ROOM).err().map(|error| (*place, error.words))).collect();
    assert!(refused.is_empty(), "{refused:?}");
    // No reader goes more than twice through the same elements, and each time takes a step for a name that is bound and none for one that is not.
    let most = u64::try_from(2 * EACH + 100).unwrap();
    for (place, text) in files {
        let (_, steps) = read_and_steps(&text);
        assert!((1..=most).contains(&steps), "{place}: {steps} steps for {} elements", 2 * EACH);
    }
}
