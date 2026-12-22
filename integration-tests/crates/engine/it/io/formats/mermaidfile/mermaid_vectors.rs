//! The drawing a Mermaid flowchart opens as: the test vectors of that end in shapes, cells and glue. The reader's own tests (`crates/mermaid`) hold the syntax and the
//! limits.

use std::collections::BTreeMap;

use diacraft_doc::{Owner, SectionKey, SheetRef, alt_text};

use crate::draw::shapes::edit::geometry;
use crate::support::opened::{Opened, assert_near, assert_white_space, near};

/// Every end of a connector is glued to the whole of a shape.
const WHOLE: u32 = 3;

/// The space between two ranks, and between two nodes of one, in inches.
const GAP: f64 = 50.0 / 96.0;

/// The texts of the nodes, by the name of each, with the master of each, `None` for a shape of its own outline.
const FORMS: [(&str, &str, Option<&str>); 13] = [
    ("a1", "a1(r)", Some("rounded_rectangle")),
    ("a2", "a2([s])", Some("terminator")),
    ("a3", "a3[[p]]", Some("predefined_process")),
    ("a4", "a4[(d)]", Some("database")),
    ("a5", "a5((c))", Some("circle")),
    ("a6", "a6>o]", None),
    ("a7", "a7{d}", Some("decision")),
    ("a8", "a8{{h}}", Some("preparation")),
    ("a9", "a9[/l/]", Some("data")),
    ("a10", "a10[\\l\\]", None),
    ("a11", "a11[/t\\]", None),
    ("a12", "a12[\\t/]", Some("manual_operation")),
    ("a13", "a13(((dc)))", None),
];

fn open(text: &str) -> Opened {
    Opened::file("t.mmd", text.as_bytes())
}

/// The name of the master of the shape called `name`, empty for a shape with none.
fn master(o: &Opened, name: &str) -> String {
    let master = o.shape(o.node(name)).master.and_then(|master| o.doc().master(master));
    master.and_then(|master| master.name_u.as_deref()).unwrap_or_default().to_owned()
}

/// The name the master `id` of the catalogue goes by.
fn called(id: &str) -> &'static str {
    diacraft_engine::stencil::find_master(id).unwrap().name
}

fn lines(o: &Opened, id: u32) -> Vec<String> {
    o.paragraphs(id).into_iter().map(|paragraph| paragraph.1).collect()
}

fn text(o: &Opened, name: &str) -> String {
    lines(o, o.node(name)).join("\n")
}

/// The connectors of the drawing as the names of the shapes their ends are glued to.
fn joined(o: &Opened) -> Vec<String> {
    let mut ends: BTreeMap<u32, [String; 2]> = BTreeMap::new();
    for (connector, cell, shape, part) in o.glue() {
        assert_eq!(part, WHOLE);
        let name = o.shape(shape).name.as_deref().unwrap_or_default().to_owned();
        ends.entry(connector).or_default()[usize::from(cell == "EndX")] = name;
    }
    ends.into_values().map(|[from, to]| format!("{from}-{to}")).collect()
}

/// The text with other line ends.
#[test]
fn v1_a_node_is_an_instance_of_its_master_and_a_link_a_glued_connector() {
    let source = "flowchart LR\nA[Start] --> B{Is it?}";
    for source in [source.to_owned(), source.replace('\n', "\r\n")] {
        let o = open(&source);
        assert_eq!((o.nodes().len(), o.connectors().len()), (2, 1));
        assert_eq!((master(&o, "A").as_str(), text(&o, "A").as_str()), (called("process"), "Start"));
        assert_eq!((master(&o, "B").as_str(), text(&o, "B").as_str()), (called("decision"), "Is it?"));
        assert_eq!(joined(&o), ["A-B"]);
        let link = o.connectors()[0];
        assert_eq!((o.num(link, "BeginArrow"), o.num(link, "EndArrow")), (0.0, 4.0));
        let (a, b) = (o.node("A"), o.node("B"));
        assert!(o.num(b, "PinX") > o.num(a, "PinX") && (o.num(b, "PinY") - o.num(a, "PinY")).abs() < 1.0e-9);
        assert_eq!(o.count("mermaid_shape_approximated"), 0);
        assert_eq!(o.result["imported"]["notes"].as_array().unwrap().len(), 0);
    }
}

#[test]
fn v2_the_ranks_follow_each_other_the_way_the_header_says() {
    let place = |header: &str| {
        let o = open(&format!("{header}\nA-->B"));
        let at = |name: &str| (o.num(o.node(name), "PinX"), o.num(o.node(name), "PinY"));
        let half = (o.num(o.node("A"), "Height") + o.num(o.node("B"), "Height")) / 2.0;
        (at("A"), at("B"), half)
    };
    let (a, b, half) = place("graph");
    assert!((a.0 - b.0).abs() < 1.0e-9 && a.1 - b.1 >= half + GAP - 1.0e-9, "{a:?} {b:?}");
    assert_eq!(place("graph TD"), (a, b, half));
    let (a, b, _) = place("graph BT");
    assert!(b.1 > a.1);
    let (a, b, _) = place("graph RL");
    assert!(b.0 < a.0);
}

#[test]
fn v6_every_pair_of_brackets_is_a_master_or_an_outline_of_its_own() {
    let o = open(&FORMS.iter().fold("flowchart TD".to_owned(), |text, (_, node, _)| format!("{text}\n{node}")));
    assert_eq!(o.nodes().len(), FORMS.len());
    for (name, _, id) in FORMS {
        assert_eq!(master(&o, name), id.map(called).unwrap_or_default(), "{name}");
    }
    assert_eq!(
        (o.count("mermaid_shape_approximated"), o.cases("mermaid_shape_approximated")),
        (3, ["round", "odd", "double circle"].map(str::to_owned).to_vec())
    );
    let circle = o.node("a5");
    assert_eq!(o.num(circle, "Width"), o.num(circle, "Height"));
}

/// The outlines, as shares of the box.
#[test]
fn the_shapes_with_their_own_outline_have_the_corners_of_the_specification() {
    let o = open("graph\nodd>o]\nleft[\\l\\]\ntrap[/t\\]\nflip@{ shape: flip-tri }\nrings(((r)))\nplain@{ shape: text }");
    for (name, corners) in [
        ("odd", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 0.5), (0.0, 0.0)]),
        ("left", vec![(-1.0, 0.0), (1.0, 0.0), (2.0, 1.0), (0.0, 1.0), (-1.0, 0.0)]),
        ("trap", vec![(0.0, 0.0), (1.0, 0.0), (2.0, 1.0), (-1.0, 1.0), (0.0, 0.0)]),
        ("flip", vec![(0.0, 1.0), (1.0, 1.0), (0.5, 0.0), (0.0, 1.0)]),
        ("plain", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]),
    ] {
        let id = o.node(name);
        let (width, height) = (o.num(id, "Width"), o.num(id, "Height"));
        // -1 is the slant from the left, a quarter of the height, and 2 the one from the right.
        let x = |share: f64| {
            if share < 0.0 {
                height * 0.25
            } else if share > 1.0 {
                width - height * 0.25
            } else {
                share * width
            }
        };
        let found = geometry(o.doc(), id);
        assert_eq!(found.len(), corners.len(), "{name}: {found:?}");
        for ((_, left, up), corner) in found.iter().zip(corners) {
            assert!(near(*left, x(corner.0)) && near(*up, corner.1 * height), "{name}: {found:?}");
        }
        let points = o.shape(id).sheet.section(&diacraft_doc::SectionKey::new("Connection", None)).unwrap().rows.len();
        assert_eq!(points, 4, "{name}");
    }
    let rings = o.shape(o.node("rings")).sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count();
    assert_eq!(rings, 2);
    let plain = o.node("plain");
    assert_eq!((o.num(plain, "LinePattern"), o.num(plain, "FillPattern")), (0.0, 0.0));
}

/// With the small circles.
#[test]
fn v7_metadata_names_the_shape_and_the_label() {
    let o = open(
        "flowchart LR\nA@{ shape: db, label: \"Orders\" }\nB@{ shape: card }\nC@{ shape: docs, label: 'Two\n   lines' }\nD@{ shape: f-circ }\nE@{ shape: sm-circ, label: \" \" }",
    );
    assert_eq!((master(&o, "A").as_str(), text(&o, "A").as_str()), (called("database"), "Orders"));
    assert_eq!((master(&o, "B").as_str(), text(&o, "B").as_str()), (called("process"), "B"));
    assert_eq!((master(&o, "C").as_str(), lines(&o, o.node("C"))), (called("multiple_documents"), vec!["Two".to_owned(), "lines".to_owned()]));
    assert_eq!(o.cases("mermaid_shape_approximated"), ["card", "f-circ", "sm-circ"]);
    let dot = o.node("D");
    assert_eq!((o.num(dot, "Width"), o.num(dot, "Height"), o.num(dot, "HideText"), o.num(dot, "FillPattern")), (0.15, 0.15, 1.0, 1.0));
    assert_eq!(o.text_cell(dot, "FillForegnd"), o.text_cell(dot, "LineColor"));
}

/// As the drawing has them.
#[test]
fn v9_a_label_has_its_lines() {
    let o = open("flowchart LR\nA[one<br>two<BR/>three<br />four]\nB[<b>x</b>]\nn[\"`Line1\nLine 2`\"]");
    assert_eq!((lines(&o, o.node("A")).len(), text(&o, "B").as_str(), lines(&o, o.node("n")).len()), (4, "<b>x</b>", 2));
    assert_eq!((o.count("mermaid_label_markup_as_text"), o.cases("mermaid_label_markup_as_text")), (1, vec!["B".to_owned()]));
}

#[test]
fn v11_the_strokes_and_the_marks_of_links_are_cells() {
    let o = open("flowchart LR\nA --- B\nA ==> C\nA -.-> D\nA ~~~ E\nA --o F\nA --x G\nA <--> H\nA o--o I\nA x--x J");
    let links = o.connectors();
    assert_eq!((links.len(), o.nodes().len()), (9, 10));
    let marks: Vec<(f64, f64)> = links.iter().map(|id| (o.num(*id, "BeginArrow"), o.num(*id, "EndArrow"))).collect();
    assert_eq!(marks, [(0.0, 0.0), (0.0, 4.0), (0.0, 4.0), (0.0, 0.0), (0.0, 10.0), (0.0, 23.0), (4.0, 4.0), (10.0, 10.0), (23.0, 23.0)]);
    let patterns: Vec<f64> = links.iter().map(|id| o.num(*id, "LinePattern")).collect();
    assert_eq!(patterns, [1.0, 1.0, 3.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
    assert_near("a thick line", o.num(links[1], "LineWeight"), 0.036_458_333);
    assert!(o.num(links[0], "LineWeight") < 0.02);
    assert_eq!((o.count("mermaid_arrow_approximated"), o.cases("mermaid_arrow_approximated")), (3, vec!["x".to_owned()]));
}

#[test]
fn v12_links_have_their_texts_and_join_every_pair() {
    let o = open("flowchart LR\nA -- yes --> B\nA -->|no| C\nA == big ==> D\nA -. maybe .-> E\nA ---->|long| F");
    let texts: Vec<String> = o.connectors().iter().map(|id| lines(&o, *id).join("\n")).collect();
    assert_eq!(texts, ["yes", "no", "big", "maybe", "long"]);
    let upright = |id: u32| (o.num(id, "Angle") + o.num(id, "TxtAngle")).abs() < 1.0e-9;
    assert!(o.connectors().into_iter().all(upright), "the labels stand upright");
    assert_eq!(joined(&open("flowchart TB\na --> b & c --> d")), ["a-b", "a-c", "b-d", "c-d"]);
}

#[test]
fn v15_subgraphs_give_their_nodes_and_no_frame() {
    let o = open("flowchart TB\nc1-->a2\nsubgraph one\na1-->a2\nend\nsubgraph ide1 [two]\nb1-->b2\nend\none --> ide1");
    assert_eq!((o.nodes().len(), joined(&o)), (5, vec!["c1-a2".to_owned(), "a1-a2".to_owned(), "b1-b2".to_owned()]));
    assert_eq!((o.count("mermaid_subgraphs_unframed"), o.cases("mermaid_link_to_subgraph_dropped")), (2, vec!["one --> ide1".to_owned()]));
    let o = open("flowchart LR\nsubgraph S\ndirection TB\nx --> y\nend");
    assert!(o.num(o.node("y"), "PinX") > o.num(o.node("x"), "PinX"));
    assert_eq!((o.count("mermaid_direction_ignored"), o.cases("mermaid_direction_ignored")), (1, vec!["S".to_owned()]));
}

/// And what takes a line and a fill away.
#[test]
fn v20_styles_and_classes_are_cells_of_the_shape() {
    let o = open(
        "flowchart LR\nclassDef default fill:#fff\nclassDef hot fill:#f00,color:#fff\nA:::hot --> B\nstyle A fill:#0f0\nC\nstyle C fill:#f9f,stroke:#333,stroke-width:4px\nD\nstyle D fill:none,stroke:none\nE\nstyle E fill:rgba(255\\,0\\,0\\,0.5),stroke-width:0,color:nonsense,font-weight:bold,font-size:16px,stroke-dasharray:5 5\nF\nstyle F stroke-dasharray: 5 5",
    );
    let [a, b, c, d, e, f] = ["A", "B", "C", "D", "E", "F"].map(|name| o.node(name));
    assert_eq!((o.text_cell(a, "FillForegnd").as_str(), o.letter(a, "Color").as_str()), ("#00FF00", "#FFFFFF"));
    assert_eq!((o.text_cell(b, "FillForegnd").as_str(), o.num(b, "FillPattern")), ("#FFFFFF", 1.0));
    assert_eq!((o.text_cell(c, "FillForegnd").as_str(), o.text_cell(c, "LineColor").as_str(), o.num(c, "FillPattern")), ("#FF99FF", "#333333", 1.0));
    assert_near("3 points", o.num(c, "LineWeight"), 0.041_666_667);
    assert_eq!((o.num(d, "FillPattern"), o.num(d, "LinePattern")), (0.0, 0.0));
    assert!((o.num(e, "FillForegndTrans") - 0.5).abs() < 0.01 && o.num(e, "LinePattern") == 0.0, "a line of no width is none, dashed or not");
    assert_eq!(o.letter(e, "Style"), "1");
    assert_near("12 points", o.letter(e, "Size").parse().unwrap(), 12.0 / 72.0);
    assert_eq!(o.num(f, "LinePattern"), 2.0);
    assert_eq!((o.count("mermaid_colour_unknown"), o.cases("mermaid_colour_unknown")), (1, vec!["nonsense".to_owned()]));
}

#[test]
fn v22_link_styles_are_cells_of_the_connector() {
    let o = open(
        "flowchart LR\nA-->B\nB-->|x|C\nlinkStyle 1 stroke:#ff3,stroke-width:4px,color:red,fill:none\nlinkStyle default stroke:blue\nlinkStyle 5 stroke:red",
    );
    let [first, second] = o.connectors()[..] else { panic!("two connectors") };
    assert_eq!((o.text_cell(first, "LineColor").as_str(), o.text_cell(second, "LineColor").as_str()), ("#0000FF", "#FFFF33"));
    assert_near("3 points", o.num(second, "LineWeight"), 0.041_666_667);
    assert_eq!(o.letter(second, "Color"), "#FF0000");
    assert_eq!(o.cases("mermaid_style_unsupported"), ["linkStyle 5"]);
}

/// Nothing of a click is in the drawing.
#[test]
fn v24_a_click_makes_no_link_and_is_counted() {
    let o = open("flowchart LR\nA-->B\nclick A \"https://example.com\" \"tip\" _blank\nclick B call cb()");
    assert_eq!((o.count("mermaid_click_ignored"), o.cases("mermaid_click_ignored")), (2, vec!["A".to_owned(), "B".to_owned()]));
    assert!(o.shapes().all(|shape| shape.sheet.sections.iter().all(|section| section.name.as_str() != "Hyperlink")));
}

#[test]
fn v25_the_accessible_title_and_description_are_the_pages_alt_text() {
    let o = open("flowchart LR\naccTitle: Big decisions\naccDescr { First line\nsecond line }\nA");
    let resolver = diacraft_doc::Resolver::new(o.doc());
    let read = alt_text::read(&resolver, &SheetRef::Page(1));
    assert_eq!((read.title.text, read.description.text), ("Big decisions", "First line\nsecond line"));
}

/// A header alone is the drawing a person starts with.
#[test]
fn a_header_alone_opens_an_empty_drawing() {
    let o = open("flowchart LR");
    assert_eq!((o.doc().pages.len(), o.shapes().count()), (1, 0));
    assert_eq!(o.page("PageWidth"), Opened::file("t.dot", b"digraph {}").page("PageWidth"));
}

/// A shape is called by its node's id, unless no shape can be, and two shapes never have one name.
#[test]
fn a_shape_is_called_by_the_id_of_its_node_where_it_can_be() {
    let o = open("graph\nSheet.5\nProcess\nSheet.6\nnode_1");
    let names: Vec<&str> = o.shapes().map(|shape| shape.name.as_deref().unwrap_or_default()).collect();
    assert_eq!((names[1], names[3]), ("Process", "node_1"));
    let unique: std::collections::BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(unique.len(), 4, "{names:?}");
    assert!(names.iter().all(|name| !name.starts_with("Sheet.")), "{names:?}");
}

/// A shape grows for its label, every line of which stays inside its text block with 0.1 inch to spare, and never shrinks.
#[test]
fn a_shape_is_as_large_as_its_label_needs_and_no_smaller_than_its_master() {
    let long = "a label of quite a few words<br>and of three<br>lines";
    let text = FORMS.iter().fold("flowchart TD".to_owned(), |text, (name, node, _)| {
        let (open, close) = (&node[name.len()..], "");
        let label = open.trim_matches(|c: char| !c.is_ascii_alphabetic());
        format!("{text}\n{name}{}{close}\n{name}L{}", open, open.replacen(label, &format!("\"{long}\""), 1))
    });
    let o = open(&text);
    // The text block without the space, in widths of a letter: the longest line has the same number of them in every shape.
    let letters = |id: u32| {
        // A shape of its own outline has no text block but its box.
        let number = |text: String| text.parse::<f64>().ok();
        let block = number(o.text_cell(id, "TxtWidth")).unwrap_or_else(|| o.num(id, "Width"));
        (block - 0.2) / number(o.letter(id, "Size")).unwrap()
    };
    let needed = letters(o.node("a1L"));
    assert!(needed > 10.0, "{needed}");
    for (name, ..) in FORMS {
        let (short, long) = (o.node(name), o.node(&format!("{name}L")));
        for cell in ["Width", "Height"] {
            assert!(o.num(long, cell) >= o.num(short, cell), "{name} {cell}");
        }
        assert!(letters(long) > needed - 1.0e-4, "{name}: {} of {needed}", letters(long));
    }
    let o = open("graph\nA\nB{B}");
    let process = diacraft_engine::stencil::find_master("process").unwrap();
    assert_eq!((o.num(o.node("A"), "Width"), o.num(o.node("A"), "Height")), (process.width, process.height));
}

/// The page is fitted round the drawing, the ways of the links are right-angle ones with curved bends, and a loop and two links of one pair are apart.
#[test]
fn the_page_is_fitted_and_links_have_ways_of_their_own() {
    let o = open("graph TD\nA --> B\nA -->|two| B\nA --> A\nB --> C\nA --> C");
    let boxes: Vec<[f64; 4]> = o.nodes().iter().map(|id| o.bounds(*id)).collect();
    let page = [o.page("PageWidth"), o.page("PageHeight")];
    assert!(boxes.iter().all(|b| b[0] >= 0.5 && b[1] >= 0.5 && b[2] <= page[0] - 0.5 && b[3] <= page[1] - 0.5), "{boxes:?} {page:?}");
    let links = o.connectors();
    // A curve's bends are in the cells of its row and not among its points.
    let curve = |link: u32| o.shape(link).sheet.section(&SectionKey::new("Geometry", Some(0))).cloned();
    assert_ne!(curve(links[0]), curve(links[1]));
    assert_eq!(
        links.iter().map(|link| o.text_cell(*link, "ConFixedCode")).position(|code| code == "1"),
        Some(1),
        "the second is held beside the first"
    );
    assert!(o.num(links[2], "Width") > 0.1 || o.num(links[2], "Height").abs() > 0.1, "a loop has a way");
    for link in links {
        assert_eq!((o.num(link, "ShapeRouteStyle"), o.num(link, "ConLineRouteExt")), (1.0, 2.0));
    }
    let alone = open("graph\nA");
    assert_white_space("one node", &[alone.bounds(alone.node("A"))], [alone.page("PageWidth"), alone.page("PageHeight")]);
}

/// The accepted text and V30.
#[test]
fn v30_five_hundred_links_open() {
    let chain = (0..500).fold("flowchart TB".to_owned(), |text, at| format!("{text}\nn{at} --> n{}", at + 1));
    let o = open(&chain);
    assert_eq!((o.nodes().len(), o.connectors().len(), o.count("mermaid_layout_refused")), (501, 500, 0));
    let side = |name: &str, count| (1..=count).map(|at| format!("{name}{at}")).collect::<Vec<_>>().join(" & ");
    let o = open(&format!("flowchart LR\n{} --> {}", side("A", 20), side("B", 25)));
    assert_eq!((o.nodes().len(), o.connectors().len()), (45, 500));
}

/// The first row of letters holds what a style says and nothing else, so that the rest comes from the master.
#[test]
fn a_style_writes_no_cell_it_does_not_name() {
    let o = open("graph\nA\nstyle A color:#123456");
    let id = o.node("A");
    let at = o.doc().find_shape(Owner::Page(1), id).unwrap();
    let section = o.doc().shape(&at).unwrap().sheet.section(&diacraft_doc::SectionKey::new("Character", None)).unwrap();
    assert_eq!(section.rows.iter().map(|row| row.cells.len()).collect::<Vec<_>>(), [1]);
    assert_near("the master's letters", o.letter(id, "Size").parse::<f64>().unwrap() * 72.0, 8.0);
}

/// Every label has letters of one size, that of the masters of Basic Flowchart, unless a style gives another. A shape whose master has that size holds no cell for it.
#[test]
fn every_label_has_letters_of_one_size() {
    let forms = FORMS.iter().fold("flowchart TD".to_owned(), |text, (_, node, _)| format!("{text}\n{node}"));
    let o = open(&format!("{forms}\na1 -->|a label| a2\nbig[Big]\nstyle big font-size:16px"));
    let points = |id: u32| o.letter(id, "Size").parse::<f64>().unwrap() * 72.0;
    for (name, ..) in FORMS {
        assert_near(name, points(o.node(name)), 8.0);
    }
    assert_near("a link", points(o.connectors()[0]), 8.0);
    assert_near("a size of its own", points(o.node("big")), 12.0);
    let has_letters = |name: &str| o.shape(o.node(name)).sheet.section(&SectionKey::new("Character", None)).is_some();
    assert_eq!(["a7", "a1", "a13"].map(has_letters), [false, true, true], "process and decision have them, Basic Shapes and own outlines do not");
}

/// A link from a circle begins on the circle's line, on the side of the other shape, whichever way the flowchart runs.
#[test]
fn a_link_leaves_a_circle_at_its_line() {
    for (direction, way) in [("LR", (1.0, 0.0)), ("RL", (-1.0, 0.0)), ("TB", (0.0, -1.0)), ("BT", (0.0, 1.0))] {
        let o = open(&format!("flowchart {direction}\nA((a)) --> B"));
        let (circle, link) = (o.node("A"), o.connectors()[0]);
        let half = o.num(circle, "Width") / 2.0;
        assert_near(direction, o.num(link, "BeginX"), o.num(circle, "PinX") + way.0 * half);
        assert_near(direction, o.num(link, "BeginY"), o.num(circle, "PinY") + way.1 * half);
    }
}
