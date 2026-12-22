//! The drawing a GraphML file opens as: the test vectors of that end in pages, shapes, cells and glue. The reader's own tests (`crates/graphml`) hold the values and
//! the limits.

use diacraft_doc::{Cell, CellAddr, Lookup, RowKey, SectionKey};
use serde_json::json;

use crate::draw::shapes::edit::{geometry, route};
use crate::run;
use crate::support::opened::{Opened, assert_near, assert_white_space, near};

const HEAD: &str =
    r#"<?xml version="1.0" encoding="UTF-8"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml">"#;

/// The keys of the looks.
const LOOKS: &str = r#"<key id="ng" for="node" yfiles.type="nodegraphics"/><key id="eg" for="edge" yfiles.type="edgegraphics"/>"#;

/// Every end of a connector is glued to the whole of a shape.
const WHOLE: u32 = 3;

type Field = (String, String, f64, String);

fn open_bytes(bytes: &[u8]) -> Opened {
    Opened::file("graph.graphml", bytes)
}

fn open(body: &str) -> Opened {
    open_bytes(format!("{HEAD}{body}</graphml>").as_bytes())
}

/// A file with looks: `inside` is what its one directed graph holds.
fn drawn(inside: &str) -> Opened {
    open(&format!(r#"{LOOKS}<graph edgedefault="directed">{inside}</graph>"#))
}

/// Node `id` drawn by a `y:ShapeNode` at `x`, `y` with a size of `w` by `h`, and `more` in it.
fn node(id: &str, [x, y, w, h]: [f64; 4], more: &str) -> String {
    looked(id, &format!(r#"<y:ShapeNode><y:Geometry x="{x}" y="{y}" width="{w}" height="{h}"/>{more}</y:ShapeNode>"#))
}

fn looked(id: &str, look: &str) -> String {
    format!(r#"<node id="{id}"><data key="ng">{look}</data></node>"#)
}

/// An edge drawn by a `y:PolyLineEdge` that holds `more`.
fn edge(source: &str, target: &str, more: &str) -> String {
    format!(r#"<edge source="{source}" target="{target}"><data key="eg"><y:PolyLineEdge>{more}</y:PolyLineEdge></data></edge>"#)
}

/// The words of the refusal of the file.
fn refused(name: &str, bytes: &[u8]) -> String {
    let dir = crate::support::native_common::Dir::new();
    let file = dir.path(name);
    std::fs::write(&file, bytes).unwrap();
    let mut s = diacraft_engine::Session::isolated();
    let error = s.execute("file.open", &json!({"path": file})).unwrap_err();
    assert!(s.document().is_none(), "nothing is kept of a file that is refused");
    error.to_string()
}

/// The Shape Data of shape `id`: the name, the label, the type and the value of each row.
fn fields(o: &Opened, id: u32) -> Vec<Field> {
    let Ok(section) = o.shape(id).sheet.section(&SectionKey::new("Property", None)).ok_or(()) else { return Vec::new() };
    let rows = section.rows.iter().map(|row| {
        let text = |cell: &str| row.cells.get(cell).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default();
        (row.name.as_deref().unwrap_or_default().to_owned(), text("Label"), text("Type").parse().unwrap(), text("Value"))
    });
    rows.collect()
}

/// A cell shape `id` holds itself.
fn own_cell<'a>(o: &'a Opened, id: u32, addr: &CellAddr) -> Option<&'a Cell> {
    match o.shape(id).sheet.lookup(addr) {
        Lookup::Found(cell) => Some(cell),
        _ => None,
    }
}

fn field(name: &str, label: &str, kind: f64, value: &str) -> Field {
    (name.to_owned(), label.to_owned(), kind, value.to_owned())
}

fn lines(o: &Opened, id: u32) -> Vec<String> {
    o.paragraphs(id).into_iter().map(|paragraph| paragraph.1).collect()
}

/// The connection rows of shape `id`: the number of each and its place on the page.
fn connection_points(o: &Opened, id: u32) -> Vec<(u32, (f64, f64))> {
    let [left, bottom, ..] = o.bounds(id);
    let section = o.shape(id).sheet.section(&SectionKey::new("Connection", None)).unwrap();
    let number = |row: &diacraft_doc::Row, cell: &str| row.cells.get(cell).unwrap().value.as_ref().unwrap().number().unwrap();
    section.rows.iter().map(|row| (row.ix.unwrap(), (left + number(row, "X"), bottom + number(row, "Y")))).collect()
}

fn ends(o: &Opened, id: u32) -> [(f64, f64); 2] {
    [("BeginX", "BeginY"), ("EndX", "EndY")].map(|(x, y)| (o.num(id, x), o.num(id, y)))
}

#[track_caller]
fn assert_at(found: (f64, f64), wanted: (f64, f64)) {
    assert!(near(found.0, wanted.0) && near(found.1, wanted.1), "{found:?}, not {wanted:?}");
}

/// The file in UTF-16.
#[test]
fn v1_two_nodes_and_an_edge_are_laid_out_down_the_page() {
    let body = r#"<graph id="G" edgedefault="undirected"><node id="a"/><node id="b"/><edge source="a" target="b"/></graph>"#;
    let text = format!("{HEAD}{body}</graphml>").replace("UTF-8", "UTF-16");
    let wide: Vec<u8> = "\u{feff}".encode_utf16().chain(text.encode_utf16()).flat_map(u16::to_le_bytes).collect();
    for o in [open(body), open_bytes(&wide)] {
        let (a, b, edge) = (o.node("a"), o.node("b"), o.connectors()[0]);
        assert_eq!((a, b, edge), (1, 2, 3));
        assert_eq!((o.doc().pages.len(), o.doc().pages.get(0).unwrap().name.as_ref()), (1, "Page-1"));
        assert_eq!((lines(&o, a), lines(&o, b)), (vec!["a".to_owned()], vec!["b".to_owned()]));
        assert_eq!(o.glue(), [(edge, "BeginX".to_owned(), a, WHOLE), (edge, "EndX".to_owned(), b, WHOLE)]);
        assert_eq!((o.num(edge, "BeginArrow"), o.num(edge, "EndArrow")), (0.0, 0.0));
        assert_eq!((o.num(a, "Width"), o.num(a, "Height")), (0.75, 0.5));
        assert!(o.num(a, "PinY") > o.num(b, "PinY") + 0.5);
        assert_eq!(geometry(o.doc(), a).len(), 5);
        assert_eq!(o.result["imported"]["notes"], json!([]));
        assert_eq!((o.result["file"]["variant"].as_str(), o.result["file"]["pages"].as_u64()), (Some("graphml"), Some(1)));
        assert!(!o.s.is_dirty() && o.s.path().is_none() && o.result["history"]["undo"] == 0);
        assert_eq!(o.doc().title.as_ref(), "graph");
        o.doc().validate().unwrap();
    }
}

#[test]
fn v2_edges_of_every_kind_come_in_the_order_of_the_file() {
    let o = open(
        r#"<graph edgedefault="directed"><edge source="a" target="b"/><node id="a"/><node id="b"/><edge source="b" target="a" directed="false"/><edge source="a" target="a"/><edge source="a" target="zz"/><hyperedge><endpoint node="a" type="in"/><endpoint node="b" type="out"/></hyperedge><hyperedge><endpoint node="a"/><endpoint node="b"/><endpoint node="a"/></hyperedge></graph>"#,
    );
    let (a, b) = (o.node("a"), o.node("b"));
    let joined: Vec<_> = o.glue().chunks(2).map(|pair| (pair[0].2, pair[1].2)).collect();
    assert_eq!(joined, [(a, b), (b, a), (a, a), (b, a)]);
    let marks: Vec<_> = o.connectors().into_iter().map(|id| (o.num(id, "BeginArrow"), o.num(id, "EndArrow"))).collect();
    assert_eq!(marks, [(0.0, 4.0), (0.0, 0.0), (0.0, 4.0), (0.0, 4.0)]);
    assert_eq!((o.count("graphml_edge_invalid"), o.count("graphml_hyperedge_dropped")), (1, 1));
    assert_eq!(o.cases("graphml_edge_invalid"), ["a->zz"]);
}

#[test]
fn v3_values_are_shape_data_of_their_type_in_the_order_of_the_keys() {
    let o = open(
        r#"<key id="d0" for="node" attr.name="color" attr.type="string"><default>yellow</default></key>
        <key id="d1" for="edge" attr.name="weight" attr.type="double"/>
        <key id="d2" for="node" attr.name="count" attr.type="int"/>
        <key id="d3" for="node" attr.name="ok" attr.type="boolean"/>
        <key id="d4" for="node" attr.name="big" attr.type="long"/>
        <key id="d5" for="all"/>
        <graph edgedefault="directed">
          <node id="n0"><data key="d0">green</data><data key="d2"> 42 </data><data key="d3">TRUE</data><data key="d4">9007199254740993</data><data key="d5">x</data></node>
          <node id="n1"><data key="d2">4.5</data><data key="d1">2</data><data key="d9">z</data></node>
          <edge source="n0" target="n1"><data key="d1">1.5e0</data></edge>
        </graph>"#,
    );
    let wanted = [
        field("color", "color", 0.0, "green"),
        field("count", "count", 2.0, "42"),
        field("ok", "ok", 3.0, "1"),
        field("big", "big", 0.0, "9007199254740993"),
        field("d5", "d5", 0.0, "x"),
    ];
    assert_eq!(fields(&o, o.node("n0")), wanted);
    assert_eq!(fields(&o, o.node("n1")), [field("color", "color", 0.0, "yellow"), field("count", "count", 0.0, "4.5")]);
    assert_eq!(fields(&o, o.connectors()[0]), [field("weight", "weight", 2.0, "1.5")]);
    let unit = |row: &str| {
        let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
        own_cell(&o, o.node("n0"), &addr).unwrap().unit.as_deref().map(str::to_owned)
    };
    assert_eq!([unit("color"), unit("ok"), unit("count")], [Some("STR".to_owned()), Some("BOOL".to_owned()), None]);
    assert_eq!((o.count("graphml_value_invalid"), o.cases("graphml_value_invalid")), (1, vec!["count=4.5".to_owned()]));
    assert_eq!((o.count("graphml_data_key_unknown"), o.cases("graphml_data_key_unknown")), (2, vec!["d1".to_owned(), "d9".to_owned()]));
}

#[test]
fn v4_the_key_called_label_gives_the_text_and_its_row_too() {
    let o = open(
        r#"<key id="k" for="node" attr.name="Label" attr.type="string"/><key id="e" for="edge" attr.name="label"/><graph edgedefault="directed"><node id="n1"><desc>first</desc><data key="k">Start</data></node><node id="n2"/><edge source="n1" target="n2"><data key="e">go</data></edge></graph>"#,
    );
    let (n1, n2, edge) = (o.node("n1"), o.node("n2"), o.connectors()[0]);
    assert_eq!([lines(&o, n1), lines(&o, n2), lines(&o, edge)], [["Start"], ["n2"], ["go"]]);
    assert_eq!(fields(&o, n1), [field("desc", "desc", 0.0, "first"), field("Label", "Label", 0.0, "Start")]);
    assert_eq!(fields(&o, edge), [field("label", "label", 0.0, "go")]);
}

/// The two nodes.
fn v5() -> String {
    let n0 = node(
        "n0",
        [0.0, 0.0, 72.0, 36.0],
        r##"<y:Fill color="#FFCC00" transparent="false"/><y:BorderStyle type="dashed" width="2.0" color="#000080"/>
        <y:NodeLabel fontFamily="Dialog" fontSize="18" fontStyle="bolditalic" textColor="#FF0000">Top</y:NodeLabel><y:Shape type="rectangle"/>"##,
    );
    let n1 = node(
        "n1",
        [144.0, 108.0, 36.0, 36.0],
        r#"<y:Fill hasColor="false" transparent="false"/><y:BorderStyle hasColor="false" type="line" width="1.0"/>
        <y:NodeLabel fontFamily="Courier" underlinedText="true">Low</y:NodeLabel><y:Shape type="ellipse"/>"#,
    );
    n0 + &n1
}

#[test]
fn v5_a_file_with_a_layout_keeps_its_places_sizes_and_looks() {
    let o = drawn(&v5());
    let (n0, n1) = (o.node("n0"), o.node("n1"));
    assert_eq!(geometry(o.doc(), n0).len(), 5);
    assert_eq!((o.num(n0, "Width"), o.num(n0, "Height")), (1.0, 0.5));
    assert_eq!(
        (o.num(n0, "FillPattern"), o.text_cell(n0, "FillForegnd"), o.text_cell(n0, "LineColor")),
        (1.0, "#FFCC00".to_owned(), "#000080".to_owned())
    );
    assert_eq!(o.num(n0, "LinePattern"), 2.0);
    assert_near("LineWeight", o.num(n0, "LineWeight"), 2.0 / 72.0);
    assert_eq!(lines(&o, n0), ["Top"]);
    let own = |id: u32, cell: &str| own_cell(&o, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), cell)).is_some();
    assert!(!own(n0, "Font") && own(n1, "Font"), "Dialog is the drawing's own font");
    assert_eq!((o.letter(n0, "Size"), o.letter(n0, "Style"), o.letter(n0, "Color")), ("0.25".to_owned(), "3".to_owned(), "#FF0000".to_owned()));
    assert_eq!(geometry(o.doc(), n1)[0].0, "Ellipse");
    assert_eq!((o.num(n1, "Width"), o.num(n1, "Height"), o.num(n1, "FillPattern"), o.num(n1, "LinePattern")), (0.5, 0.5, 0.0, 0.0));
    assert_eq!((lines(&o, n1), o.letter(n1, "Font"), o.letter(n1, "Style")), (vec!["Low".to_owned()], "Courier".to_owned(), "4".to_owned()));
    assert_near("Size", o.letter(n1, "Size").parse().unwrap(), 12.0 / 72.0);
    assert_near("across", o.num(n1, "PinX") - o.num(n0, "PinX"), 1.75);
    assert_near("down", o.num(n1, "PinY") - o.num(n0, "PinY"), -1.5);
    let page = ["PageWidth", "PageHeight"].map(|cell| o.page(cell));
    for id in [n0, n1] {
        let [left, bottom, right, top] = o.bounds(id);
        assert!(left >= 0.0 && bottom >= 0.0 && right <= page[0] && top <= page[1]);
    }
    assert!(page[0] < 4.0 && page[1] < 4.0, "the page is fitted round the two: {page:?}");
    assert_eq!(o.result["imported"]["notes"], json!([]));
}

#[test]
fn v6_an_edge_keeps_its_path_and_its_fixed_ports() {
    let o = drawn(
        &(v5()
            + &edge(
                "n0",
                "n1",
                r##"<y:Path sx="36" sy="0" tx="0" ty="-18"><y:Point x="162" y="18"/></y:Path><y:LineStyle type="line" width="1.0" color="#000000"/><y:Arrows source="none" target="standard"/><y:EdgeLabel>yes</y:EdgeLabel><y:BendStyle smoothed="false"/>"##,
            )),
    );
    let (n0, n1, edge) = (o.node("n0"), o.node("n1"), o.connectors()[0]);
    let pin = |id: u32| (o.num(id, "PinX"), o.num(id, "PinY"));
    let path = route(o.doc(), edge);
    assert_eq!(path.len(), 3);
    assert_at(path[0], (pin(n0).0 + 0.5, pin(n0).1));
    assert_at(path[1], (pin(n1).0, pin(n0).1));
    assert_at(path[2], (pin(n1).0, pin(n1).1 + 0.25));
    let rows: Vec<_> = geometry(o.doc(), edge).into_iter().map(|row| row.0).collect();
    assert_eq!(rows, ["MoveTo", "LineTo", "LineTo"]);
    assert_eq!(["ConFixedCode", "BeginArrow", "EndArrow"].map(|cell| o.num(edge, cell)), [3.0, 0.0, 5.0]);
    assert_eq!(lines(&o, edge), ["yes"]);
    assert_eq!(o.glue(), [(edge, "BeginX".to_owned(), n0, 103), (edge, "EndX".to_owned(), n1, 100)]);
    assert_eq!((connection_points(&o, n0).len(), connection_points(&o, n1).len()), (4, 4), "no row is added");
    assert_eq!(o.result["imported"]["notes"], json!([]));
}

/// A port inside the node. The edge ends where its line leaves the outline, and stays at that place of the side when the node is made twice as high.
#[test]
fn a_port_inside_its_node_is_held_where_the_line_meets_the_outline() {
    let mut o = drawn(
        &(node("a", [0.0, 0.0, 72.0, 36.0], r#"<y:Shape type="rectangle"/>"#)
            + &node("b", [216.0, -54.0, 72.0, 36.0], r#"<y:Shape type="rectangle"/>"#)
            + &edge("a", "b", r#"<y:Path sx="12" sy="0" tx="0" ty="0"><y:Point x="72" y="12"/><y:Point x="144" y="12"/></y:Path>"#)),
    );
    let (a, edge) = (o.node("a"), o.connectors()[0]);
    // From (48, 18) to (72, 12): the port is inside, and the line comes to the right side at (72, 12), a third of the height below the top.
    let side = |o: &Opened| {
        let [_, bottom, right, top] = o.bounds(a);
        (right, bottom + (top - bottom) * 2.0 / 3.0)
    };
    assert_at(ends(&o, edge)[0], side(&o));
    let glue = o.glue();
    assert_eq!((glue[0].3, connection_points(&o, a).len()), (104, 5), "a row of its own past the four");
    assert_at(connection_points(&o, a)[4].1, side(&o));
    let [left, bottom, ..] = o.bounds(a);
    run(&mut o.s, "shape.resize", json!({"page": 1, "id": a, "x": left, "y": bottom, "width": 1.0, "height": 1.0}));
    assert_near("Height", o.num(a, "Height"), 1.0);
    assert_at(ends(&o, edge)[0], side(&o));
    assert_at(route(o.doc(), edge)[0], side(&o));
}

/// Two edges from one port meet the outline at two places, so each has a row, and edges that meet it at one place share theirs.
#[test]
fn edges_of_one_port_have_a_connection_point_where_each_meets_the_outline() {
    let boxed = r#"<y:Shape type="rectangle"/>"#;
    let to = |x: f64, y: f64| edge("a", "b", &format!(r#"<y:Path sx="1" sy="1" tx="0" ty="0"><y:Point x="{x}" y="{y}"/></y:Path>"#));
    // The port is at (37, 19). The first two lines leave through the right side 0.3 units apart, and the third through the bottom.
    let o = drawn(
        &(node("a", [0.0, 0.0, 72.0, 36.0], boxed)
            + &node("b", [300.0, 300.0, 72.0, 36.0], boxed)
            + &to(107.0, 23.0)
            + &to(107.0, 23.6)
            + &to(71.0, 87.0)),
    );
    let glue: Vec<u32> = o.glue().iter().filter(|end| end.1 == "BeginX").map(|end| end.3).collect();
    assert_eq!(glue, [104, 104, 105]);
    let [left, bottom, right, top] = o.bounds(o.node("a"));
    let points = connection_points(&o, o.node("a"));
    assert_eq!(points.len(), 6);
    assert_at(points[4].1, (right, top - 21.0 / 72.0));
    assert_at(points[5].1, (left + 45.5 / 72.0, bottom));
    assert_eq!(o.count("graphml_port_unsupported"), 0);
}

/// A node may have more ports than a shape has connection points. The ends past them are glued to the whole shape with their path kept, and those that meet the outline at a point that is there
/// share it still.
#[test]
fn a_node_with_more_ports_than_connection_points_opens_and_the_rest_are_counted() {
    let boxed = r#"<y:Shape type="rectangle"/>"#;
    let mut body = node("hub", [0.0, 0.0, 4_000.0, 40.0], boxed) + &node("b", [0.0, 900.0, 4_000.0, 40.0], boxed);
    // 260 places along the bottom side, 10 units apart, none of them its middle.
    for at in 0..260 {
        let x = f64::from(at) * 10.0 - 1_995.0;
        body.push_str(&edge("hub", "b", &format!(r#"<y:Path sx="{x}" sy="20" tx="{x}" ty="-20"/>"#)));
    }
    body.push_str(&edge("hub", "b", r#"<y:Path sx="-1995" sy="20" tx="0" ty="0"/>"#));
    let o = drawn(&body);
    let hub = o.node("hub");
    assert_eq!(connection_points(&o, hub).len(), 256);
    let begins: Vec<u32> = o.glue().iter().filter(|end| end.1 == "BeginX").map(|end| end.3).collect();
    assert_eq!((begins.len(), begins.iter().filter(|part| **part == WHOLE).count()), (261, 8));
    assert_eq!((begins[251], begins[252], begins[260]), (355, WHOLE, 104));
    // Eight at each of the two nodes.
    assert_eq!((o.count("graphml_port_unsupported"), o.cases("graphml_port_unsupported")), (16, vec!["hub".to_owned(), "b".to_owned()]));
    let [left, bottom, ..] = o.bounds(hub);
    let last = o.connectors()[259];
    assert_at(ends(&o, last)[0], (left + (2_000.0 + 595.0) / 72.0, bottom));
    assert_eq!(o.num(last, "ConFixedCode"), 3.0);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the table's fifteen shapes are exact in f64")]
fn v7_each_shape_has_the_outline_of_the_table() {
    let kinds = [
        ("rectangle", &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)][..]),
        ("roundrectangle", &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        ("ellipse", &[]),
        ("diamond", &[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]),
        ("triangle", &[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]),
        ("trapezoid", &[(0.0, 0.0), (1.0, 0.0), (0.75, 1.0), (0.25, 1.0)]),
        ("trapezoid2", &[(0.25, 0.0), (0.75, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        ("parallelogram", &[(0.0, 0.0), (0.75, 0.0), (1.0, 1.0), (0.25, 1.0)]),
        ("hexagon", &[(0.25, 0.0), (0.75, 0.0), (1.0, 0.5), (0.75, 1.0), (0.25, 1.0), (0.0, 0.5)]),
        ("octagon", &[(0.25, 0.0), (0.75, 0.0), (1.0, 0.25), (1.0, 0.75), (0.75, 1.0), (0.25, 1.0), (0.0, 0.75), (0.0, 0.25)]),
        ("rectangle3d", &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        ("fatarrow", &[(0.0, 0.25), (0.6, 0.25), (0.6, 0.0), (1.0, 0.5), (0.6, 1.0), (0.6, 0.75), (0.0, 0.75)]),
        ("fatarrow2", &[(1.0, 0.75), (0.4, 0.75), (0.4, 1.0), (0.0, 0.5), (0.4, 0.0), (0.4, 0.25), (1.0, 0.25)]),
        ("star5", &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        ("blob", &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
    ];
    let at = |place: usize| [0.0, 80.0 * place as f64, 100.0, 50.0];
    let mut body: String =
        kinds.iter().enumerate().map(|(place, (kind, _))| node(kind, at(place), &format!(r#"<y:Shape type="{kind}"/>"#))).collect();
    body.push_str(&node("none", at(kinds.len()), ""));
    let o = drawn(&body);
    let (w, h) = (100.0 / 72.0, 50.0 / 72.0);
    for (kind, corners) in kinds {
        let id = o.node(kind);
        assert_near("Width", o.num(id, "Width"), w);
        assert_near("Height", o.num(id, "Height"), h);
        let rows = geometry(o.doc(), id);
        if corners.is_empty() {
            assert_eq!(rows[0].0, "Ellipse");
            continue;
        }
        assert_eq!(rows.len(), corners.len() + 1, "{kind}");
        for (row, corner) in rows.iter().zip(corners.iter().chain(corners.first())) {
            assert!(near(row.1, corner.0 * w) && near(row.2, corner.1 * h), "{kind}: {row:?} and not {corner:?}");
        }
    }
    assert_near("Rounding", o.num(o.node("roundrectangle"), "Rounding"), 5.0 / 72.0);
    assert_eq!(geometry(o.doc(), o.node("none")).len(), 5);
    assert_eq!(o.count("graphml_shape_approximated"), 9);
    assert_eq!(o.cases("graphml_shape_approximated"), ["parallelogram", "hexagon", "octagon", "rectangle3d", "fatarrow"]);
}

#[test]
fn v8_each_arrow_has_the_mark_of_the_table() {
    let wanted = [
        ("standard", 5.0),
        ("delta", 4.0),
        ("white_delta", 16.0),
        ("diamond", 22.0),
        ("white_diamond", 22.0),
        ("plain", 3.0),
        ("short", 2.0),
        ("concave", 5.0),
        ("convex", 6.0),
        ("circle", 10.0),
        ("transparent_circle", 20.0),
        ("dash", 24.0),
        ("skewed_dash", 23.0),
        ("t_shape", 24.0),
        ("crows_foot_one", 24.0),
        ("crows_foot_one_mandatory", 25.0),
        ("crows_foot_many_mandatory", 28.0),
        ("crows_foot_one_optional", 30.0),
        ("crows_foot_many_optional", 29.0),
        ("none", 0.0),
        ("nosuch", 4.0),
    ];
    let mut body = r#"<node id="a"/><node id="b"/>"#.to_owned();
    for (name, _) in wanted {
        body.push_str(&edge("a", "b", &format!(r#"<y:Arrows source="none" target="{name}"/>"#)));
    }
    body.push_str(&edge("a", "b", r#"<y:Arrows source="white_diamond" target="none"/>"#));
    let o = drawn(&body);
    let edges = o.connectors();
    for (edge, (name, mark)) in edges.iter().zip(wanted) {
        assert_eq!((o.num(*edge, "BeginArrow"), o.num(*edge, "EndArrow")), (0.0, mark), "{name}");
        assert_eq!((o.num(*edge, "BeginArrowSize"), o.num(*edge, "EndArrowSize")), (2.0, 2.0));
    }
    assert_eq!((o.num(edges[21], "BeginArrow"), o.num(edges[21], "EndArrow")), (22.0, 0.0));
    assert_eq!((o.count("graphml_arrow_approximated"), o.count("graphml_value_invalid")), (3, 1));
    assert_eq!(o.cases("graphml_arrow_approximated"), ["diamond", "concave", "t_shape"]);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's six fills are exact in f64")]
fn v9_fills_and_lines_with_transparency_gradients_and_bad_colours() {
    let fill = |place: usize, fill: &str| node(&format!("f{place}"), [0.0, 60.0 * place as f64, 40.0, 40.0], fill);
    let o = drawn(
        &(fill(0, r##"<y:Fill color="#11223380"/>"##)
            + &fill(1, r##"<y:Fill color="#abcdef"/>"##)
            + &fill(2, r##"<y:Fill color="#FFF"/>"##)
            + &fill(3, r##"<y:Fill color="#00FF00" color2="#0000FF"/>"##)
            + &fill(4, r#"<y:BorderStyle type="dashed_dotted" width="0"/>"#)
            + &fill(5, r##"<y:BorderStyle type="dashed_dotted" color="#00FF0040"/>"##)),
    );
    let colour = |name: &str| (o.num(o.node(name), "FillPattern"), o.text_cell(o.node(name), "FillForegnd"));
    assert_eq!(colour("f0"), (1.0, "#112233".to_owned()));
    assert_near("FillForegndTrans", o.num(o.node("f0"), "FillForegndTrans"), 0.498);
    assert_eq!(colour("f1"), (1.0, "#ABCDEF".to_owned()));
    assert_eq!(colour("f2").0, 0.0);
    assert_eq!(colour("f3"), (1.0, "#00FF00".to_owned()));
    assert_eq!(o.num(o.node("f4"), "LinePattern"), 0.0);
    let f5 = o.node("f5");
    assert_eq!((o.num(f5, "LinePattern"), o.text_cell(f5, "LineColor")), (4.0, "#00FF00".to_owned()));
    assert_near("LineColorTrans", o.num(f5, "LineColorTrans"), 0.749);
    assert_near("LineWeight", o.num(f5, "LineWeight"), 1.0 / 72.0);
    assert_eq!((o.count("graphml_value_invalid"), o.count("graphml_gradient_approximated")), (1, 1));
}

/// With the background of a label drawn.
#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's labels are a small count, exact in f64")]
fn v10_labels_are_set_placed_and_counted() {
    let label = |place: usize, label: &str| node(&format!("l{place}"), [0.0, 60.0 * place as f64, 90.0, 40.0], label);
    let o = drawn(
        &(label(0, r#"<y:NodeLabel alignment="left" modelName="internal" modelPosition="b">one&#10;two</y:NodeLabel>"#)
            + &label(1, r#"<y:NodeLabel modelName="internal" modelPosition="tr">t</y:NodeLabel>"#)
            + &label(2, r#"<y:NodeLabel modelName="sides" modelPosition="n">out</y:NodeLabel>"#)
            + &label(3, r#"<y:NodeLabel hasText="false"/><y:NodeLabel>second</y:NodeLabel><y:NodeLabel>third</y:NodeLabel>"#)
            + &label(4, r#"<y:NodeLabel visible="false">hid</y:NodeLabel>"#)
            + &label(5, r#"<y:NodeLabel>&lt;html&gt;&lt;b&gt;A&lt;/b&gt;&lt;br&gt;B&lt;/html&gt;</y:NodeLabel>"#)
            + &label(6, r##"<y:NodeLabel hasBackgroundColor="true" backgroundColor="#FFFF00" rotationAngle="270.0">r</y:NodeLabel>"##)
            + &label(7, "<y:NodeLabel>tidy<y:LabelModel><y:SmartNodeLabelModel/></y:LabelModel>\n  <y:ModelParameter/>\n</y:NodeLabel>")
            + &label(8, r#"<y:NodeLabel hasText="false"/>"#)
            + &edge("l0", "l1", "<y:EdgeLabel>p</y:EdgeLabel><y:EdgeLabel>q</y:EdgeLabel>")),
    );
    let at = |place: usize| o.node(&format!("l{place}"));
    let paragraphs = |place: usize| o.paragraphs(at(place)).into_iter().map(|(align, text)| format!("{align}:{text}")).collect::<Vec<_>>();
    assert_eq!((paragraphs(0), o.num(at(0), "VerticalAlign")), (vec!["0:one".to_owned(), "0:two".to_owned()], 2.0));
    assert_eq!((paragraphs(1), o.num(at(1), "VerticalAlign")), (vec!["2:t".to_owned()], 0.0));
    assert_eq!((paragraphs(2), o.num(at(2), "VerticalAlign")), (vec!["1:out".to_owned()], 1.0));
    assert_eq!((o.count("graphml_label_moved"), o.cases("graphml_label_moved")), (1, vec!["l2".to_owned()]));
    assert_eq!(paragraphs(3), ["1:second"]);
    assert_eq!((o.count("graphml_label_dropped"), o.cases("graphml_label_dropped")), (2, vec!["l3".to_owned(), "l0->l1".to_owned()]));
    assert_eq!((paragraphs(4), o.num(at(4), "HideText")), (vec!["1:hid".to_owned()], 1.0));
    assert_eq!((paragraphs(5), o.count("graphml_label_html_as_text")), (vec!["1:A".to_owned(), "1:B".to_owned()], 1));
    assert_eq!((paragraphs(6), o.text_cell(at(6), "TextBkgnd")), (vec!["1:r".to_owned()], "#FFFF00".to_owned()));
    assert_eq!((o.count("graphml_label_style_dropped"), o.cases("graphml_label_style_dropped")), (1, vec!["rotationAngle".to_owned()]));
    assert_eq!(paragraphs(7), ["1:tidy"], "the white space that sets the child elements apart is no text");
    assert!(o.shape(at(8)).text.is_none(), "a label with no text is not the node's name");
    assert_eq!(lines(&o, o.connectors()[0]), ["p"]);
}

/// A label is as wide as its lines, beyond its node too, unless the file sizes it by the node. The page holds the whole of it.
#[test]
fn a_label_wider_than_its_node_is_not_broken() {
    let text = "a label much wider than the node it is the label of";
    let narrow = |id: &str, y: f64, policy: &str| {
        node(id, [0.0, y, 20.0, 20.0], &format!(r#"<y:NodeLabel {policy}>{text}</y:NodeLabel><y:Shape type="rectangle"/>"#))
    };
    let o = drawn(&(narrow("whole", 0.0, r#"autoSizePolicy="content""#) + &narrow("broken", 300.0, r#"autoSizePolicy="node_width""#)));
    let (whole, broken) = (o.node("whole"), o.node("broken"));
    assert_near("the node", o.num(whole, "Width"), 20.0 / 72.0);
    let wide = o.num(whole, "TxtWidth");
    assert!(wide > 3.0, "{wide}");
    let block = |id: u32| diacraft_engine::draw::text_block_place(o.doc(), 1, id).unwrap().width;
    assert_near("a block as wide as the text", block(whole), wide);
    assert_near("a block as wide as the node, at which the lines are broken", block(broken), 20.0 / 72.0);
    let middle = o.num(whole, "PinX");
    assert!(middle >= wide / 2.0 && middle + wide / 2.0 <= o.page("PageWidth"), "the page holds the label: {middle}, {wide}");
}

/// A label the file places by a box of its own stands there, under its node or beside it, and goes with it. One with no box is drawn in the middle of its node.
#[test]
fn a_label_outside_its_node_stands_where_the_file_has_it() {
    let label = |id: &str, y: f64, attributes: &str| {
        node(id, [0.0, y, 40.0, 40.0], &format!(r#"<y:NodeLabel {attributes}>the label</y:NodeLabel><y:Shape type="ellipse"/>"#))
    };
    let mut o = drawn(
        &(label("under", 0.0, r#"modelName="custom" x="-20" y="44" width="80" height="18""#)
            + &label("beside", 100.0, r#"modelName="sides" modelPosition="e" x="44" y="11" width="60" height="18""#)
            + &label("fitted", 400.0, r#"modelName="custom" autoSizePolicy="node_width" x="0" y="44" width="40" height="18""#)
            + &label("free", 200.0, r#"modelName="custom""#)
            + &label("outside", 300.0, r#"modelName="sides" modelPosition="s""#)),
    );
    assert_eq!((o.count("graphml_label_moved"), o.cases("graphml_label_moved")), (1, vec!["outside".to_owned()]));
    let wanted = [("under", (0.0, -33.0)), ("beside", (54.0, 0.0)), ("fitted", (0.0, -33.0)), ("free", (0.0, 0.0)), ("outside", (0.0, 0.0))];
    let check = |o: &Opened| {
        for (name, (across, up)) in wanted {
            let id = o.node(name);
            let block = diacraft_engine::draw::text_block_place(o.doc(), 1, id).unwrap();
            let [low, _, high, _] = block.corners;
            assert!(name != "fitted" || near(block.width, 40.0 / 72.0), "as wide as its node: {}", block.width);
            assert_at(((low.0 + high.0) / 2.0, (low.1 + high.1) / 2.0), (o.num(id, "PinX") + across / 72.0, o.num(id, "PinY") + up / 72.0));
        }
    };
    check(&o);
    let ids = wanted.map(|(name, _)| o.node(name));
    run(&mut o.s, "shape.move", json!({"page": 1, "ids": ids, "dx": 0.5, "dy": 0.25}));
    check(&o);
}

/// The file, its group marked `kind` with the look `active` in use.
fn v11(kind: &str, active: &str) -> Opened {
    let inner = |id: &str, x: f64| node(id, [x, 36.0, 72.0, 36.0], "");
    drawn(&format!(
        r##"<node id="g" yfiles.foldertype="{kind}"><data key="ng"><y:ProxyAutoBoundsNode><y:Realizers active="{active}">
          <y:GroupNode><y:Geometry x="0" y="0" width="216" height="108"/><y:Fill color="#F5F5F5"/>
            <y:NodeLabel modelName="internal" modelPosition="t">Team</y:NodeLabel><y:Shape type="roundrectangle"/><y:State closed="false"/></y:GroupNode>
          <y:GroupNode><y:Geometry x="0" y="0" width="80" height="40"/><y:NodeLabel>Team</y:NodeLabel><y:State closed="true"/></y:GroupNode>
        </y:Realizers></y:ProxyAutoBoundsNode></data>
          <graph id="g:" edgedefault="directed">{}{}<edge source="g::a" target="g::b"/></graph></node>
        {}<edge source="c" target="g"/><edge source="c" target="g::a"/>"##,
        inner("g::a", 18.0),
        inner("g::b", 126.0),
        inner("c", 288.0)
    ))
}

/// A group is a container with its members, and a closed one is the same drawing, counted.
#[test]
fn v11_a_group_is_a_container_round_its_members() {
    for (kind, active, opened) in [("group", "0", 0), ("folder", "1", 1)] {
        let mut o = v11(kind, active);
        let (g, a, b, c) = (o.node("g"), o.node("g::a"), o.node("g::b"), o.node("c"));
        assert_eq!((g, a, b, c), (1, 2, 3, 4), "a frame is before its members");
        assert_eq!((o.num(g, "Width"), o.num(g, "Height"), o.text_cell(g, "FillForegnd")), (3.0, 1.5, "#F5F5F5".to_owned()));
        assert_eq!((lines(&o, g), o.num(g, "VerticalAlign")), (vec!["Team".to_owned()], 0.0));
        for (id, across) in [(a, -0.75), (b, 0.75), (c, 3.0)] {
            assert_eq!((o.num(id, "Width"), o.num(id, "Height")), (1.0, 0.5));
            assert_near("PinY", o.num(id, "PinY"), o.num(g, "PinY"));
            assert_near("PinX", o.num(id, "PinX") - o.num(g, "PinX"), across);
        }
        assert_eq!((o.count("graphml_nesting_unframed"), o.count("graphml_group_opened")), (0, opened));
        let [inner, to_group, to_member] = o.connectors()[..] else { panic!("three connectors") };
        let joined: Vec<_> = o.glue().iter().map(|end| (end.0, end.2, end.3)).collect();
        let wanted = [(inner, a, 3), (inner, b, 3), (to_group, c, 3), (to_group, g, 3), (to_member, c, 3), (to_member, a, 3)];
        assert_eq!(joined, wanted);
        // The engine holds it for a container of the two, which keeps its size.
        let list = run(&mut o.s, "container.info", json!({"page": 1, "ids": [g]}));
        let found = &list["containers"][0];
        assert_eq!((found["id"].as_u64(), found["members"].clone()), (Some(u64::from(g)), json!([a, b])), "{list}");
        assert_eq!(found["resize"], "none", "{list}");
        let before = o.num(b, "PinX");
        run(&mut o.s, "shape.move", json!({"page": 1, "ids": [g], "dx": 0.5, "dy": 0.0}));
        assert_near("a member goes with it", o.num(b, "PinX"), before + 0.5);
        o.doc().validate().unwrap();
    }
}

#[test]
fn v13_a_graph_inside_a_plain_node_has_no_frame() {
    let o = open(
        r#"<graph edgedefault="undirected"><node id="n0"/><node id="n5"><graph id="n5:" edgedefault="undirected"><node id="n5::n0"/><node id="n5::n1"/><edge source="n5::n0" target="n5::n1"/></graph></node><edge source="n5::n1" target="n0"/></graph>"#,
    );
    assert_eq!(["n0", "n5", "n5::n0", "n5::n1"].map(|name| o.node(name)), [1, 2, 3, 4]);
    assert_eq!((o.nodes().len(), o.connectors().len()), (4, 2));
    assert!(o.shapes().all(|shape| shape.sheet.cell("Relationships").is_none()));
    assert_eq!((o.count("graphml_nesting_unframed"), o.cases("graphml_nesting_unframed")), (1, vec!["n5".to_owned()]));
}

#[test]
fn v14_an_end_at_a_port_is_glued_to_the_whole_shape() {
    let o = open(
        r#"<graph edgedefault="directed"><node id="n0"><port name="North"/></node><node id="n1"/><edge source="n0" target="n1" sourceport="North" targetport="South"/></graph>"#,
    );
    assert_eq!(o.glue().iter().map(|end| end.3).collect::<Vec<_>>(), [WHOLE, WHOLE]);
    assert_eq!(o.count("graphml_port_unsupported"), 2);
    assert_eq!(o.cases("graphml_port_unsupported"), ["n0:North", "n1:South"]);
}

#[test]
fn v15_a_layout_with_a_node_missing_is_made_anew() {
    let o = drawn(&(v5() + r#"<node id="n2"/>"#));
    let pin = |name: &str| (o.num(o.node(name), "PinX"), o.num(o.node(name), "PinY"));
    let (n0, n1) = (pin("n0"), pin("n1"));
    assert!(!near(n1.0 - n0.0, 1.75) || !near(n1.1 - n0.1, -1.5));
    assert_eq!((o.count("graphml_layout_partial"), o.cases("graphml_layout_partial")), (1, vec!["n2".to_owned()]));
    let mut boxes = ["n0", "n1", "n2"].map(|name| o.bounds(o.node(name)));
    boxes.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert!(boxes.windows(2).all(|pair| pair[0][2] <= pair[1][0] || pair[0][1] >= pair[1][3] || pair[1][1] >= pair[0][3]), "{boxes:?}");
}

#[test]
fn v16_looks_with_no_outline_here_are_boxes_and_nothing_they_name_is_opened() {
    let at = |place: usize| format!(r#"<y:Geometry x="0" y="{}" width="60" height="40"/>"#, place * 80);
    let o = drawn(
        &(looked("d", &format!(r#"<y:GenericNode configuration="com.yworks.flowchart.decision">{}</y:GenericNode>"#, at(0)))
            + &looked("i", &format!(r#"<y:ImageNode>{}<y:Image href="file:///etc/passwd"/></y:ImageNode>"#, at(1)))
            + &looked("s", &format!("<y:SVGNode>{}</y:SVGNode>", at(2)))
            + &node("l", [0.0, 240.0, 60.0, 40.0], r#"<y:NodeLabel icon="http://example.invalid/i.png">l</y:NodeLabel><y:Shape type="rectangle"/>"#)),
    );
    for name in ["d", "i", "s", "l"] {
        assert_eq!(geometry(o.doc(), o.node(name)).len(), 5, "{name}");
        assert_near("Width", o.num(o.node(name), "Width"), 60.0 / 72.0);
    }
    assert_eq!(o.cases("graphml_shape_approximated"), ["com.yworks.flowchart.decision", "ImageNode", "SVGNode"]);
    assert_eq!((o.count("graphml_shape_approximated"), o.count("graphml_external_ignored")), (3, 2));
    assert_eq!(o.cases("graphml_external_ignored"), ["href", "icon"]);
}

#[test]
fn v17_each_graph_at_the_top_is_a_page() {
    let o = open(
        r#"<graph id="first" edgedefault="directed"><node id="a"/><node id="b"><locator xlink:href="other.graphml" xmlns:xlink="http://www.w3.org/1999/xlink"/></node><foo/></graph><graph id="First" edgedefault="directed"><node id="c"/></graph>"#,
    );
    let pages: Vec<_> = o.doc().pages.iter().map(|page| (page.name.to_string(), page.shapes.len())).collect();
    assert_eq!(pages, [("first".to_owned(), 2), ("Page-2".to_owned(), 1)], "a name that is taken is not given again");
    assert_eq!(["graphml_graphs_paged", "graphml_external_ignored", "graphml_element_unknown"].map(|class| o.count(class)), [1, 1, 1]);
    assert_eq!((o.cases("graphml_external_ignored"), o.cases("graphml_element_unknown")), (vec!["locator".to_owned()], vec!["foo".to_owned()]));
    let none = refused("a.graphml", format!(r#"{HEAD}<key id="k"/></graphml>"#).as_bytes());
    assert!(none.contains("there is no graph in the file"), "{none}");
}

#[test]
fn v18_what_could_expand_or_fetch_is_refused_and_so_is_what_is_no_graphml() {
    let around = |prolog: &str, label: &str| format!(r#"{prolog}<graphml><graph edgedefault="directed"><node id="{label}"/></graph></graphml>"#);
    let bomb = r#"<!DOCTYPE graphml [<!ENTITY a "aaaaaaaaaa"><!ENTITY b "&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;">]>"#;
    let cases = [
        (around(bomb, "&b;"), "refused"),
        (around(r#"<!DOCTYPE graphml [<!ENTITY x SYSTEM "file:///etc/passwd">]>"#, "&x;"), "refused"),
        (around(r#"<!DOCTYPE graphml SYSTEM "http://graphml.graphdrawing.org/dtds/graphml.dtd">"#, "a"), "refused"),
        (around(r#"<?xml version="1.0" encoding="ISO-8859-1"?>"#, "a"), "line 1"),
        ("<svgs/>".to_owned(), "not a GraphML file"),
        (String::new(), "line 1"),
        (format!(r#"{HEAD}<graph edgedefault="directed"><node id="a">"#), "line 1"),
    ];
    for (file, words) in cases {
        let said = refused("a.graphml", file.as_bytes());
        assert!(said.contains(words) && !said.contains("passwd"), "{said}");
    }
}

#[test]
fn v24_bad_sizes_proxies_and_repeated_names_are_mended_and_counted() {
    let o = open(
        r#"<graph edgedefault="directed" parse.nodes="4000000000" parse.edges="-1" parse.order="nodesfirst"><edge source="a" target="b"/><node id="a"/><node id="b"/></graph>"#,
    );
    assert_eq!((o.nodes().len(), o.connectors().len(), o.result["imported"]["notes"].clone()), (2, 1, json!([])));
    let proxy = r#"<y:ProxyShapeNode><y:Realizers active="7"><y:ShapeNode><y:Geometry x="60" y="0" width="72" height="36"/><y:Shape type="ellipse"/></y:ShapeNode></y:Realizers></y:ProxyShapeNode>"#;
    let o = drawn(
        &(looked("bad", r#"<y:ShapeNode><y:Geometry x="0" y="0" width="-5" height="NaN"/><y:Shape type="rectangle"/></y:ShapeNode>"#)
            + &looked("proxy", proxy)
            + &node("dup", [0.0, 90.0, 30.0, 30.0], r#"<y:Shape type="rectangle"/>"#)
            + &node("dup", [0.0, 180.0, 30.0, 30.0], "")),
    );
    assert_near("Width", o.num(o.node("bad"), "Width"), 30.0 / 72.0);
    assert_near("Height", o.num(o.node("bad"), "Height"), 30.0 / 72.0);
    assert_eq!(geometry(o.doc(), o.node("proxy"))[0].0, "Ellipse");
    assert_eq!(o.cases("graphml_value_invalid"), ["width=-5", "height=NaN", "active=7"]);
    assert_eq!((o.nodes().len(), o.count("graphml_node_invalid"), o.cases("graphml_node_invalid")), (3, 1, vec!["dup".to_owned()]));
}

#[test]
fn v25_compressed_graphml_is_refused_in_words_that_name_it() {
    // A ZIP archive, a gzip stream of GraphML, one that is cut short and an empty file.
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut gzip, b"<graphml/>").unwrap();
    for bytes in [b"PK\x03\x04".to_vec(), gzip.finish().unwrap(), b"\x1f\x8b\x08".to_vec(), Vec::new()] {
        let said = refused("plan.graphmlz", &bytes);
        assert!(said.contains("compressed GraphML"), "{said}");
    }
}

#[test]
fn v26_an_edge_from_middle_to_middle_is_drawn_between_the_outlines() {
    let boxed = r#"<y:Shape type="rectangle"/>"#;
    let o = drawn(
        &(node("n0", [0.0, 0.0, 72.0, 36.0], boxed)
            + &node("n1", [144.0, 0.0, 72.0, 36.0], boxed)
            + &edge("n0", "n1", r#"<y:Path sx="0" sy="0" tx="0" ty="0"/>"#)),
    );
    let edge = o.connectors()[0];
    let [begin, end] = ends(&o, edge);
    assert_at(begin, (o.num(1, "PinX") + 0.5, o.num(1, "PinY")));
    assert_at(end, (o.num(2, "PinX") - 0.5, o.num(2, "PinY")));
    assert_eq!(o.glue().iter().map(|end| end.3).collect::<Vec<_>>(), [WHOLE, WHOLE]);
}

/// A group in a file with no layout is as large as its members need, stands clear of the nodes beside it, and has its heading above what it holds.
#[test]
fn a_group_with_no_place_of_its_own_is_laid_out_round_its_members() {
    let o = open(
        r#"<graph edgedefault="directed"><node id="a"/>
          <node id="outer" yfiles.foldertype="group"><graph>
            <node id="b"/><node id="c"/><edge source="b" target="c"/>
            <node id="inner" yfiles.foldertype="group"><graph><node id="d"/><node id="e"/></graph></node>
            <edge source="c" target="d"/></graph></node>
          <node id="z"/><edge source="a" target="b"/><edge source="e" target="z"/></graph>"#,
    );
    let bounds = |name: &str| o.bounds(o.node(name));
    let holds = |frame: &str, member: &str| {
        let (round, inside) = (bounds(frame), bounds(member));
        round[0] < inside[0] && round[1] < inside[1] && inside[2] < round[2] && inside[3] + 0.25 < round[3]
    };
    for (frame, member) in [("outer", "b"), ("outer", "c"), ("outer", "inner"), ("inner", "d"), ("inner", "e")] {
        assert!(holds(frame, member), "{frame} {:?} and {member} {:?}", bounds(frame), bounds(member));
    }
    let apart = |one: &str, other: &str| {
        let (a, b) = (bounds(one), bounds(other));
        a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1]
    };
    for (one, other) in [("a", "outer"), ("z", "outer"), ("b", "c"), ("c", "inner"), ("d", "e"), ("a", "z")] {
        assert!(apart(one, other), "{one} and {other}");
    }
    assert!(bounds("a")[1] > bounds("outer")[3] && bounds("z")[3] < bounds("outer")[1], "down the page, as the edges go");
    assert_eq!(o.count("graphml_layout_partial"), 0);
    let frames = ["outer", "inner"].map(|name| o.node(name));
    let mut s = o.s;
    let list = run(&mut s, "container.info", json!({"page": 1, "ids": frames}));
    assert_eq!(list["containers"].as_array().unwrap().len(), 2, "{list}");
}

/// The drawing survives a save in DiaCraft's own format and in a VSDX package: its glue, its path, its ties and its values.
#[test]
fn a_drawing_is_the_same_after_a_save_and_an_open() {
    for extension in ["diacraft", "vsdx"] {
        let mut o = v11("group", "0");
        let dir = crate::support::native_common::Dir::new();
        let file = dir.path(&format!("saved.{extension}"));
        run(&mut o.s, "file.save_as", json!({"path": file}));
        let again = Opened::file(&format!("again.{extension}"), &std::fs::read(&file).unwrap());
        assert_eq!(again.glue(), o.glue(), "{extension}");
        for id in 1..=4 {
            assert!(o.bounds(id).iter().zip(again.bounds(id)).all(|(a, b)| near(*a, b)), "{extension}: {id}");
            assert_eq!(again.text_cell(id, "Relationships"), o.text_cell(id, "Relationships"));
        }
        for id in o.connectors() {
            let (one, other) = (route(o.doc(), id), route(again.doc(), id));
            assert!(
                one.len() == other.len() && one.iter().zip(&other).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1)),
                "{extension}: {one:?} {other:?}"
            );
        }
    }
}

/// A loop whose path leaves its node and comes back at one point is drawn with its arrowhead, so its two ends are apart, and it is the file's path otherwise.
#[test]
fn a_loop_whose_ends_meet_its_node_at_one_point_has_two_ends() {
    let boxed = r#"<y:Shape type="rectangle"/>"#;
    // Out of the middle of the right side and back along the one line: both ends meet the outline at the same point.
    for points in [r#"<y:Point x="200" y="18"/>"#, r#"<y:Point x="110" y="18"/><y:Point x="200" y="18"/>"#] {
        let path = format!(r#"<y:Path sx="0" sy="0" tx="0" ty="0">{points}</y:Path><y:Arrows source="none" target="standard"/>"#);
        let o = drawn(&(node("a", [0.0, 0.0, 72.0, 36.0], boxed) + &edge("a", "a", &path)));
        let (a, id) = (o.node("a"), o.connectors()[0]);
        let line = route(o.doc(), id);
        let (first, last) = (line[0], line[line.len() - 1]);
        assert!((last.0 - first.0).hypot(last.1 - first.1) > 1.0e-5, "{points}: {line:?}");
        assert_at(first, (o.num(a, "PinX") + 0.5, o.num(a, "PinY")));
        assert_eq!((o.num(id, "ConFixedCode"), o.num(id, "EndArrow")), (3.0, 5.0));
        assert_eq!(o.glue(), [(id, "BeginX".to_owned(), a, WHOLE), (id, "EndX".to_owned(), a, WHOLE)]);
    }
}

/// A loop whose two ports are one place has both ends at one point of the outline. The second end has a connection point of its own beside the first, and the next such loop uses it too.
#[test]
fn a_loop_glued_to_a_connection_point_has_a_second_point_beside_it() {
    let path = r#"<y:Path sx="36" sy="0" tx="36" ty="0"><y:Point x="200" y="18"/></y:Path><y:Arrows source="none" target="standard"/>"#;
    let looped = edge("a", "a", path);
    let o = drawn(&(node("a", [0.0, 0.0, 72.0, 36.0], r#"<y:Shape type="rectangle"/>"#) + &looped + &looped));
    let a = o.node("a");
    // The first end of each is on the point in the middle of the right side, the second on the one made beside it.
    assert_eq!(o.glue().iter().map(|end| end.3).collect::<Vec<_>>(), [103, 104, 103, 104]);
    for id in o.connectors() {
        let line = route(o.doc(), id);
        let (first, last) = (line[0], line[line.len() - 1]);
        assert!((last.0 - first.0).hypot(last.1 - first.1) > 1.0e-5, "{line:?}");
        assert_at(first, (o.num(a, "PinX") + 0.5, o.num(a, "PinY")));
        assert_eq!(o.num(id, "EndArrow"), 5.0);
    }
}

/// For a graph that brings no positions: half an inch of white space stands round what is drawn, on every side.
#[test]
fn a_graph_laid_out_has_half_an_inch_of_white_space_on_every_side() {
    let o = open(&format!(
        r#"{LOOKS}<graph edgedefault="directed"><node id="a"/><node id="b"/><node id="c"/><edge source="a" target="b"/><edge source="a" target="c"/></graph>"#
    ));
    let boxes: Vec<_> = o.nodes().into_iter().map(|id| o.bounds(id)).collect();
    assert_white_space("laid out", &boxes, [o.page("PageWidth"), o.page("PageHeight")]);
    // The same graph with groups is laid out a level at a time, and has the same white space.
    let o = open(&format!(
        r#"{LOOKS}<graph edgedefault="directed"><node id="g" yfiles.foldertype="group"><graph><node id="a"/><node id="b"/><edge source="a" target="b"/></graph></node></graph>"#
    ));
    let boxes: Vec<_> = o.nodes().into_iter().map(|id| o.bounds(id)).collect();
    assert_white_space("with a group", &boxes, [o.page("PageWidth"), o.page("PageHeight")]);
}

/// A graph whose file gives every place keeps the page it had: it ends at what is drawn.
#[test]
fn a_graph_with_positions_has_no_white_space_added() {
    let boxed = r#"<y:Shape type="rectangle"/>"#;
    let o = drawn(&(node("a", [0.0, 0.0, 72.0, 36.0], boxed) + &node("b", [144.0, 72.0, 72.0, 36.0], boxed) + &edge("a", "b", "")));
    let boxes: Vec<_> = o.nodes().into_iter().map(|id| o.bounds(id)).collect();
    let (left, bottom) = (boxes.iter().map(|b| b[0]).fold(f64::MAX, f64::min), boxes.iter().map(|b| b[1]).fold(f64::MAX, f64::min));
    assert!(left < 0.02 && bottom < 0.02, "{boxes:?}");
}
