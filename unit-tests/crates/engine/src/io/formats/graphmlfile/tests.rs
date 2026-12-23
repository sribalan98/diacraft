use super::*;
use crate::HeldMemory;
use crate::error::OpenProblem;

fn drawn(text: &str) -> (Document, Imported) {
    read(text.as_bytes(), "graphs/Plan one.GraphML", 1 << 30).unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

#[test]
fn a_file_is_told_by_the_end_of_its_name() {
    for yes in ["a.graphml", "/x/y.GRAPHML", "C:\\a.b.GraphMl"] {
        assert!(is_named(yes) && is_ours(yes, b"<") && !is_ours(yes, b"PK\x03\x04"), "{yes}");
        assert_eq!(crate::import::file_limit(yes, b""), Some(16 << 20));
    }
    for no in ["graphml", ".graphml", "a.graphmlz", "a.graphml.txt", "", "a.xml"] {
        assert!(!is_named(no), "{no}");
        assert_eq!(crate::import::file_limit(no, b""), None);
    }
    assert!(is_ours("a.graphmlz", b"PK\x03\x04"), "to be refused in words of its own");
}

#[test]
fn the_drawing_is_called_after_its_file_and_the_card_names_it() {
    let (doc, imported) = drawn("<graphml><graph/></graphml>");
    assert_eq!((doc.title.as_ref(), imported.name.as_str(), doc.pages.len()), ("Plan one", "Plan one.GraphML", 1));
}

#[test]
fn a_file_with_another_name_is_left_to_the_next_reader() {
    let file = b"<graphml><graph><node id=\"a\"/></graph></graphml>";
    assert!(read_unattended(file, "a.xml").unwrap().is_none());
    assert!(read_unattended(file, "a.graphml").unwrap().is_some());
    assert!(read_unattended(b"PK\x03\x04", "a.graphml").unwrap().is_none());
    let refused = read_unattended(b"<graphml>\n<graph></graphml>", "a.graphml").unwrap_err();
    assert!(refused.contains("(graphml_damaged): the XML cannot be read at line 2"), "{refused}");
    assert!(read_unattended(b"", "a.graphmlz").unwrap_err().contains("(graphml_compressed)"));
}

/// What is charged for a drawing before it is made is at least what the model is counted to hold: the nodes, their values and labels, the frames and their ties, the edges and their paths, and the
/// connection points.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test drawing's charged and held byte counts are small, exact in f64")]
fn the_charge_is_at_least_what_the_drawing_holds() {
    let looks = r#"<key id="ng" for="node" yfiles.type="nodegraphics"/><key id="eg" for="edge" yfiles.type="edgegraphics"/>"#;
    let node = |at: usize, more: &str| {
        format!(
            r##"<node id="n{at}"><data key="ng"><y:ShapeNode><y:Geometry x="{}" y="0" width="90" height="40"/><y:Fill color="#11223344"/><y:BorderStyle color="#11223344" width="2"/><y:NodeLabel backgroundColor="#FFFFFF" textColor="#01020304" fontFamily="Courier" modelName="internal" modelPosition="tl">one&#10;two</y:NodeLabel><y:Shape type="octagon"/></y:ShapeNode></data>{more}</node>"##,
            at * 100
        )
    };
    let edge = |at: usize, more: &str| {
        format!(
            r##"<edge source="n{}" target="n{}"><data key="eg"><y:PolyLineEdge>{more}<y:LineStyle color="#11223344"/><y:EdgeLabel>one&#10;two</y:EdgeLabel></y:PolyLineEdge></data></edge>"##,
            at % 9,
            at % 7
        )
    };
    let nodes = |count: usize| (0..count).map(|at| node(at, "")).collect::<String>();
    let keys: String = (0..60).map(|at| format!(r#"<key id="k{at}" for="all" attr.name="value {at}"><default>text {at}</default></key>"#)).collect();
    let points = r#"<y:Point x="5" y="7"/>"#.repeat(400);
    let cases = [
        ("nodes", format!("{looks}<graph>{}</graph>", nodes(200))),
        ("edges", format!("{looks}<graph>{}{}</graph>", nodes(9), (0..200).map(|at| edge(at, "")).collect::<String>())),
        ("values", format!("{keys}<graph>{}</graph>", (0..60).map(|at| format!("<node id=\"n{at}\"/>")).collect::<String>())),
        ("paths", format!("{looks}<graph>{}{}</graph>", nodes(9), edge(1, &format!("<y:Path>{points}</y:Path>")).repeat(9))),
        (
            "points",
            format!(
                "{looks}<graph>{}{}</graph>",
                nodes(9),
                (0..250)
                    .map(|at| edge(0, &format!(r#"<y:Path sx="{}" sy="20" tx="1" ty="1"/>"#, f64::from(at) * 0.3 - 40.0))
                        .replace("n0\"><data", "n1\"><data"))
                    .collect::<String>()
            ),
        ),
        (
            "members",
            format!(
                r#"<graph><node id="g" yfiles.foldertype="group"><graph>{}</graph></node></graph>"#,
                (0..300).map(|at| format!("<node id=\"n{at}\"/>")).collect::<String>()
            ),
        ),
    ];
    for (kind, body) in cases {
        let text = format!(r#"<graphml xmlns:y="http://www.yworks.com/xml/graphml">{body}</graphml>"#);
        let Drawing { graphs, notes } = diacraft_graphml::read(text.as_bytes(), 1 << 30).unwrap();
        let mut making = Making { meter: Meter { left: u64::MAX }, families: Families::new(), ruler: Ruler::new(), notes };
        let mut doc = Document::new_blank();
        fill_page(&mut doc, 0, &graphs[0], &mut making).unwrap();
        let charged = u64::MAX - making.meter.left;
        let held = diacraft_sheetxml::model::held_bytes_of([&doc], u64::MAX);
        println!("CHARGE {kind}: charged {charged}, held {held} ({:.2})", held as f64 / charged as f64);
        assert!(charged >= held, "{kind}: charged {charged}, and the model holds {held}");
    }
}

/// A quarter of the nodes and of the edges a file may hold, each with the look the drawing program gives it, open in a quarter of the memory a read has: what a drawing takes grows with its
/// shapes, and a page of this many is worked out in parts as the largest is.
#[test]
fn a_quarter_of_the_largest_graph_opens_with_its_looks_in_a_quarter_of_the_memory() {
    use std::fmt::Write as _;

    let (nodes, edges) = (diacraft_graphml::MAX_NODES / 4, diacraft_graphml::MAX_EDGES / 4);
    let mut body = String::new();
    for at in 0..nodes {
        let (x, y) = (at % 64 * 100, at / 64 * 80);
        write!(
            body,
            r##"<node id="n{at}"><data key="ng"><y:ShapeNode><y:Geometry x="{x}" y="{y}" width="60" height="30"/><y:Fill color="#FFCC00"/><y:BorderStyle type="line" width="1.0" color="#000000"/><y:NodeLabel fontFamily="Dialog" fontSize="12">node {at}</y:NodeLabel><y:Shape type="rectangle"/></y:ShapeNode></data></node>"##
        )
        .unwrap();
    }
    for at in 0..edges {
        let (source, target, port) = (at % nodes, (at * 7 + 1) % nodes, at % 25);
        write!(
            body,
            r##"<edge source="n{source}" target="n{target}"><data key="eg"><y:PolyLineEdge><y:Path sx="{port}" sy="5" tx="3" ty="1"><y:Point x="{at}" y="{port}"/></y:Path><y:LineStyle type="line" width="1.0" color="#000000"/><y:Arrows source="none" target="standard"/><y:EdgeLabel>e{at}</y:EdgeLabel></y:PolyLineEdge></data></edge>"##
        )
        .unwrap();
    }
    let keys = r#"<key id="ng" for="node" yfiles.type="nodegraphics"/><key id="eg" for="edge" yfiles.type="edgegraphics"/>"#;
    let text = format!(r#"<graphml xmlns:y="http://www.yworks.com/xml/graphml">{keys}<graph>{body}</graph></graphml>"#);
    let (doc, imported) = read(text.as_bytes(), "a.graphml", diacraft_vsdx::MAX_MEMORY / 4).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(doc.pages.get(0).unwrap().shapes.len(), nodes + edges);
    assert!(imported.notes.is_empty(), "{:?}", imported.notes);
}

#[test]
fn a_graph_the_memory_left_cannot_hold_is_refused_in_words() {
    let text = format!("<graphml><graph>{}</graph></graphml>", (0..500).map(|at| format!("<node id=\"n{at}\"/>")).collect::<String>());
    let refusal = read(text.as_bytes(), "a.graphml", 4 << 20).unwrap_err();
    assert_eq!(refusal.trouble, Trouble::Memory);
    let alone = refusal.said(&HeldMemory::default(), 0);
    assert!(alone.contains("too big to open safely (graphml_out_of_memory)"), "{alone}");
    let beside = HeldMemory { drawing: 700, stencils: 30, process: 900 };
    assert!(refusal.said(&beside, 0).contains("not enough memory beside what is open (graphml_out_of_memory)"));
    assert!(matches!(refusal.problem(&beside), OpenProblem::OutOfMemory) && matches!(refusal.problem(&HeldMemory::default()), OpenProblem::TooBig));
}
