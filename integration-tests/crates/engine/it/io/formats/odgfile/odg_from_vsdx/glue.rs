//! The connections of a drawing that no element of an `.odg` says: an end or a shape held by a guide, a shape glued by its side, a row that names a shape the page does not hold, and a row that names no
//! part. Each is in the file read again as the drawing has it, and what other programs do not hold is told.

use diacraft_doc::{Connect, Document};
use serde_json::{Value, json};

use super::{Trip, differences, page, rect, root_style};
use crate::run;
use crate::support::odg_build::{content_of, package, part_bytes, read_back};
use diacraft_testkit::package::{DIR, Pkg, VsdxBuilder};
use diacraft_testkit::scenejson_media::png;

/// DiaCraft's document file in an `.odg`.
const DATA: &str = "DiaCraft/document.xml";

type Row = (u32, Option<String>, Option<u32>, u32, Option<String>, Option<u32>);

/// A shape of the page: its `ID` and what its element holds after it.
fn shape(id: u32, attrs: &str, inner: &str) -> String {
    format!(r#"<Shape ID="{id}" LineStyle="0" FillStyle="0" TextStyle="0" {attrs}>{inner}</Shape>"#)
}

/// A connector from (4, 5) to (6, 8) with the ID 3.
fn connector() -> String {
    shape(
        3,
        r#"Type="Shape" NameU="Dynamic connector" Name="Dynamic connector""#,
        concat!(
            r#"<Cell N="PinX" V="5" F="GUARD((BeginX+EndX)/2)"/><Cell N="PinY" V="6.5" F="GUARD((BeginY+EndY)/2)"/><Cell N="Width" V="2" F="GUARD(EndX-BeginX)"/>"#,
            r#"<Cell N="Height" V="3" F="GUARD(EndY-BeginY)"/><Cell N="LocPinX" V="1" F="GUARD(Width*0.5)"/><Cell N="LocPinY" V="1.5" F="GUARD(Height*0.5)"/>"#,
            r#"<Cell N="BeginX" V="4"/><Cell N="BeginY" V="5"/><Cell N="EndX" V="6"/><Cell N="EndY" V="8"/><Cell N="ObjType" V="2"/>"#,
            r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#,
            r#"<Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="3"/></Row></Section>"#
        ),
    )
}

/// The connector with a formula in the cell `name`, which holds `value`.
fn connector_with(cells: &[(&str, &str, &str)]) -> String {
    cells.iter().fold(connector(), |sheet, (name, value, formula)| {
        let (from, to) = (format!(r#"<Cell N="{name}" V="{value}"/>"#), format!(r#"<Cell N="{name}" V="{value}" F="{formula}"/>"#));
        assert!(sheet.contains(&from), "the connector has the cell {name}");
        sheet.replace(&from, &to)
    })
}

/// An upright guide at 4 inches, or a level one at 5, with the ID 4.
fn guide(upright: bool) -> String {
    let (x, y, angle) = if upright { ("4", "0", "1.570796326794897") } else { ("0", "5", "0") };
    let inner = format!(
        concat!(
            r#"<Cell N="PinX" V="{}"/><Cell N="PinY" V="{}"/><Cell N="Width" V="1"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/><Cell N="Angle" V="{}"/>"#,
            r#"<Section N="Geometry" IX="0"><Row T="InfiniteLine" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/><Cell N="A" V="1"/><Cell N="B" V="0"/></Row></Section>"#
        ),
        x, y, angle
    );
    shape(4, r#"Type="Guide" NameU="Guide" Name="Guide""#, &inner)
}

/// The rectangle 5 with `n` connection points.
fn points(n: u32) -> String {
    let rows: String = (0..n)
        .map(|ix| {
            format!(
                r#"<Row T="Connection" IX="{ix}"><Cell N="X" V="0.5"/><Cell N="Y" V="0.25"/><Cell N="DirX" V="0"/><Cell N="DirY" V="0"/><Cell N="Type" V="0"/></Row>"#
            )
        })
        .collect();
    rect(5, 3.0, 9.0).replace("<Text>", &format!(r#"<Section N="Connection">{rows}</Section><Text>"#))
}

fn connect(from: (u32, &str, u32), to: (u32, &str, u32)) -> String {
    format!(r#"<Connect FromSheet="{}" FromCell="{}" FromPart="{}" ToSheet="{}" ToCell="{}" ToPart="{}"/>"#, from.0, from.1, from.2, to.0, to.1, to.2)
}

fn begin(to: (u32, &str, u32)) -> String {
    connect((3, "BeginX", 9), to)
}

fn end(to: (u32, &str, u32)) -> String {
    connect((3, "EndX", 12), to)
}

/// A drawing of the shapes and the `Connect` rows given.
fn drawing(shapes: &[String], rows: &[String]) -> Vec<u8> {
    VsdxBuilder::new().styles(&root_style("")).page(page("", &shapes.concat()).connects(&rows.concat())).build()
}

/// [`drawing`] of two rectangles, the connector and the shapes `more`.
fn glued(rows: &[String], more: &[String]) -> Vec<u8> {
    let shapes = [&[rect(1, 3.0, 5.0), rect(2, 7.0, 8.0), connector()], more].concat();
    drawing(&shapes, rows)
}

/// The rows of the first page as the file has them, in no order.
fn rows(doc: &Document) -> Vec<Row> {
    let text = |cell: &Option<std::sync::Arc<str>>| cell.as_deref().map(str::to_owned);
    let row = |c: &Connect| (c.from_sheet, text(&c.from_cell), c.from_part, c.to_sheet, text(&c.to_cell), c.to_part);
    let mut out: Vec<Row> = doc.pages.get(0).unwrap().connects.iter().filter(|c| !c.derived).map(row).collect();
    out.sort();
    out
}

/// The words of the save that tell of connections with no place in the format.
fn told(said: &Value) -> Vec<String> {
    let words = said["warnings"].as_array().cloned().unwrap_or_default();
    words.iter().filter_map(Value::as_str).filter(|w| w.contains("connection") && w.contains("no place in")).map(str::to_owned).collect()
}

/// The file of `bytes` holds the drawing with every row as it was, and the save tells of `untied` connections that other programs do not hold.
fn kept(what: &str, bytes: &[u8], untied: usize) -> Trip {
    let trip = Trip::try_of(bytes).unwrap_or_else(|words| panic!("{what}: not saved: {words}"));
    assert_eq!(rows(&trip.after()), rows(&trip.before), "{what}");
    let said = told(&trip.said);
    match untied {
        0 => assert_eq!(said, Vec::<String>::new(), "{what}"),
        1 => assert!(said.len() == 1 && said[0].starts_with("1 connection of page 1 "), "{what}: {said:?}"),
        n => assert!(said.len() == 1 && said[0].starts_with(&format!("{n} connections of page 1 ")), "{what}: {said:?}"),
    }
    trip.same();
    trip
}

/// **Every row of glue is in the file read again with its cells and its parts**, and the note counts those between two shapes of the page that other programs do not hold. What names a shape the page does
/// not hold ties nothing, so nothing is told of it. An element says the glue of a connector to a connector, as LibreOffice reads and holds it.
#[test]
fn every_connection_of_a_page_is_saved_and_told_where_it_has_no_place() {
    let upright = [guide(true)];
    let cases: Vec<(&str, Vec<u8>, usize)> = vec![
        ("both ends on whole shapes", glued(&[begin((1, "PinX", 3)), end((2, "PinX", 3))], &[]), 0),
        ("both ends on one shape", glued(&[begin((1, "PinX", 3)), end((1, "PinX", 3))], &[]), 0),
        ("the end before the begin", glued(&[end((2, "PinX", 3)), begin((1, "PinX", 3))], &[]), 0),
        ("an end on a connection point", glued(&[begin((5, "Connections.X1", 100))], &[points(1)]), 0),
        ("an end on the sixth connection point", glued(&[begin((5, "Connections.X6", 105))], &[points(6)]), 0),
        ("an end on a point the shape has not", glued(&[begin((5, "Connections.X9", 108))], &[points(1)]), 0),
        ("an end on a shape the page has not", glued(&[begin((99, "PinX", 3))], &[]), 0),
        ("an end on two shapes", glued(&[begin((1, "PinX", 3)), begin((2, "PinX", 3))], &[]), 1),
        ("an end on a guide", glued(&[begin((4, "PinX", 0))], &upright), 1),
        ("an end on a guide and the other on a shape", glued(&[begin((4, "PinX", 0)), end((2, "PinX", 3))], &upright), 1),
        ("a shape on a guide", glued(&[connect((1, "PinX", 1), (4, "PinX", 0))], &upright), 1),
        ("a shape on another by its side", glued(&[connect((1, "AlignLeft", 5), (2, "AlignRight", 7))], &[]), 1),
        ("a row from a shape the page has not", glued(&[connect((99, "BeginX", 9), (1, "PinX", 3))], &[]), 0),
        ("a row of a cell nobody lists", glued(&[connect((3, "Controls.Row_1", 100), (1, "PinX", 3))], &[]), 1),
        ("a control on a shape", glued(&[connect((2, "Controls.X1", 100), (1, "Connections.X1", 100))], &[]), 1),
        (
            "a connector on a connector",
            {
                let other = connector().replace(r#"ID="3""#, r#"ID="6""#).replace("Dynamic connector", "Dynamic connector.6");
                glued(&[begin((6, "Connections.X1", 100))], &[other])
            },
            0,
        ),
    ];
    for (what, bytes, untied) in cases {
        kept(what, &bytes, untied);
    }
}

/// **A row that names no part, and one that names no cell either, is the glue its cells say**: the file names the two shapes for other programs, and the row comes back with what it left out left out.
#[test]
fn a_connection_that_names_no_parts_is_the_glue_its_cells_say() {
    let bare = |from: &str, to: u32, rest: &str| format!(r#"<Connect FromSheet="3" FromCell="{from}" ToSheet="{to}"{rest}/>"#);
    for (what, rest) in [("no parts", r#" ToCell="PinX""#), ("no parts and no cell", "")] {
        let trip = kept(what, &glued(&[bare("BeginX", 1, rest), bare("EndX", 2, rest)], &[]), 0);
        let content = content_of(&trip.bytes());
        assert!(content.contains("draw:start-shape=") && content.contains("draw:end-shape="), "{what}: other programs hold both ends: {content}");
    }
    let to_point = r#" ToCell="Connections.X3""#;
    let trip = kept("no part and the cell of a point", &glued(&[bare("BeginX", 5, to_point)], &[points(3)]), 0);
    let content = content_of(&trip.bytes());
    assert!(content.contains("draw:start-shape=") && content.contains("draw:start-glue-point="), "{content}");
}

/// The two rows of a line glued to the level guide 4 by the place of its begin.
fn on_level_guide() -> Vec<String> {
    vec![connect((3, "BeginX", 7), (4, "Angle", 4)), connect((3, "BeginY", 8), (4, "Angle", 4))]
}

/// **A guide holds what is glued to it in the file opened again as it did before**: the guide moved by the same step gives the same drawing in the session that opened the VSDX file and in the one that
/// opened the `.odg`, for the end of a line and for a shape, and so does the guide moved again after a save. The place of an end on a level guide is two rows, and the save counts each.
#[test]
fn a_guide_of_the_file_moves_what_is_glued_to_it() {
    let held = connector_with(&[("BeginX", "4", "Sheet.4!PinX")]);
    let line = drawing(&[rect(1, 3.0, 5.0), held, guide(true)], &[begin((4, "PinX", 0))]);
    let box_held = rect(1, 4.0, 5.0).replace(r#"<Cell N="PinX" V="4"/>"#, r#"<Cell N="PinX" V="4" F="Sheet.4!PinX"/>"#);
    let shape_held = drawing(&[box_held, rect(2, 7.0, 8.0), guide(true)], &[connect((1, "PinX", 1), (4, "PinX", 0))]);
    let level = drawing(&[rect(1, 3.0, 5.0), connector_with(&[("BeginY", "5", "Sheet.4!PinY")]), guide(false)], &on_level_guide());
    for (what, bytes, untied) in [("the end of a line", line, 1), ("a shape", shape_held, 1), ("a line on a level guide", level, 2)] {
        let trip = kept(what, &bytes, untied);
        let (mut first, mut again) = (trip.first(), trip.open());
        for s in [&mut first, &mut again] {
            run(s, "guide.move", json!({ "id": 4, "at": 4.5 }));
        }
        let same = |a: &diacraft_engine::Session, b: &diacraft_engine::Session| {
            let (a, b) = (a.document().unwrap(), b.document().unwrap());
            assert_eq!(differences(a, b), Vec::<String>::new(), "{what}");
            assert_eq!(rows(a), rows(b), "{what}");
        };
        same(&first, &again);
        run(&mut again, "file.save", json!({}));
        let mut saved = trip.open();
        same(&first, &saved);
        for s in [&mut first, &mut saved] {
            run(s, "guide.move", json!({ "id": 4, "at": 3.5 }));
        }
        same(&first, &saved);
    }
}

/// **An end that is taken off its guide is free in the file saved again**, and the row is gone from it.
#[test]
fn an_end_that_leaves_its_guide_leaves_the_file_too() {
    let trip = kept("an end on a guide", &glued(&[begin((4, "PinX", 0)), end((2, "PinX", 3))], &[guide(true)]), 1);
    let mut s = trip.open();
    run(&mut s, "connector.reconnect", json!({ "id": 3, "end": "begin", "target": { "x": 1.0, "y": 2.0 } }));
    let edited = s.document().unwrap().clone();
    assert_eq!(rows(&edited).len(), 1, "the edit took the row of the begin");
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(told(&said), Vec::<String>::new());
    let after = trip.after();
    assert_eq!(rows(&after), rows(&edited));
    assert_eq!(differences(&edited, &after), Vec::<String>::new());
}

/// **A flat drawing has no place for DiaCraft's data**, so a shape held to a guide in one is where it is in the file saved, and nothing holds it there; the save says so, and so does its check.
#[test]
fn a_flat_drawing_tells_the_connections_it_leaves_out() {
    let dir = crate::support::native_common::Dir::new();
    let flat = crate::support::odg_build::Drawing::new()
        .page(r#"<draw:rect draw:name="A" svg:x="12cm" svg:y="10cm" svg:width="4cm" svg:height="2cm"><text:p/></draw:rect>"#)
        .flat_bytes();
    let mut s = crate::support::native_common::pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("plan.fodg", &flat) }));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "guide.add", json!({ "page": page, "orientation": "vertical", "at": 3.0 }));
    // The left edge is 4.72 inches from the page's: the move ends 0.04 off the guide, which pulls it the rest of the way.
    let moved = run(&mut s, "shape.move", json!({ "ids": [1], "dx": 3.04 - 12.0 / 2.54, "dy": 0.0, "snap": true }));
    assert_eq!(moved["snap"]["held"], json!([1]), "{moved}");
    assert_eq!(rows(s.document().unwrap()).len(), 1);
    let said = run(&mut s, "file.save", json!({}));
    let words = told(&said);
    assert!(words.len() == 1 && words[0].contains("flat drawing (.fodg)"), "{said}");
    assert!(said["checked"]["classes"].as_array().unwrap().iter().any(|c| c["class"] == json!("connections")), "{said}");
    let mut again = crate::support::native_common::pinned();
    run(&mut again, "file.open", json!({ "path": dir.path("plan.fodg") }));
    assert_eq!(rows(again.document().unwrap()), []);
}

/// **Two reasons in one drawing**: a connector whose line is an arc, with one end on a guide and its other end's row naming no part, on a root style that holds page cells.
#[test]
fn a_drawing_with_several_things_the_format_has_no_place_for_is_saved() {
    let arc = connector().replace(
        r#"<Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="3"/></Row>"#,
        r#"<Row T="EllipticalArcTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="3"/><Cell N="A" V="1.5"/><Cell N="B" V="0.5"/><Cell N="C" V="0"/><Cell N="D" V="1"/></Row>"#,
    );
    assert!(arc.contains("EllipticalArcTo"));
    let shapes = [rect(1, 3.0, 5.0), rect(2, 7.0, 8.0), arc, guide(true)].concat();
    let connects = [begin((4, "PinX", 0)), r#"<Connect FromSheet="3" FromCell="EndX" ToSheet="2" ToCell="PinX"/>"#.to_owned()].concat();
    let bytes = VsdxBuilder::new()
        .styles(&root_style(r#"<Cell N="PageLeftMargin" V="0.25"/><Cell N="PageWidth" V="8.5"/>"#))
        .page(page("", &shapes).connects(&connects))
        .build();
    kept("an arc, a guide and a row with no part", &bytes, 1);
}

/// The picture 6, 2 by 1 with its middle at (3, 9), with `n` connection points, the first at a quarter of its width and height and each a tenth of an inch right of the one before, and the cells `more`.
fn picture(n: u32, more: &str) -> String {
    let rows: String = (0..n)
        .map(|ix| {
            let x = 0.5 + f64::from(ix) / 10.0;
            format!(
                r#"<Row T="Connection" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="0.25"/><Cell N="DirX" V="0"/><Cell N="DirY" V="0"/><Cell N="Type" V="0"/></Row>"#
            )
        })
        .collect();
    let inner = format!(
        concat!(
            r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="9"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>{more}"#,
            r#"<Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2" F="Width*1"/><Cell N="ImgHeight" V="1" F="Height*1"/>"#,
            r#"<Section N="Connection">{rows}</Section><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData>"#
        ),
        more = more,
        rows = rows
    );
    shape(6, r#"Type="Foreign" NameU="Picture" Name="Picture""#, &inner)
}

/// A drawing of a rectangle, the connector glued to the point `part` of [`picture`], and the picture.
fn to_picture(n: u32, part: u32, more: &str) -> Vec<u8> {
    const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
    let shapes = [rect(2, 7.0, 8.0), connector(), picture(n, more)].concat();
    let cell = format!("Connections.X{}", part + 1);
    let spec = page("", &shapes).connects(&begin((6, &cell, 100 + part))).rel("rId1", IMAGE, "../media/image1.png");
    let media = Pkg::new().default_type("png", "image/png").part_without_override(&format!("{DIR}/media/image1.png"), png());
    VsdxBuilder::new().styles(&root_style("")).page(spec).with(media).build()
}

/// **A connector is glued to any point of a picture, the fifth and the later ones too**: each row is a glue point of the picture's frame, after the image, where other programs end the connector.
#[test]
fn a_connector_is_glued_to_any_point_of_a_picture() {
    let turned = r#"<Cell N="Angle" V="0.5235987755982988"/>"#;
    let mirrored = r#"<Cell N="FlipX" V="1"/><Cell N="FlipY" V="1"/>"#;
    for (what, n, part, more) in [
        ("the first of one", 1, 0, ""),
        ("the fifth of six", 6, 4, ""),
        ("the last of six", 6, 5, ""),
        ("the fifth of a turned picture", 6, 4, turned),
        ("the fifth of a mirrored picture", 6, 4, mirrored),
        ("a point the picture has not", 2, 7, ""),
    ] {
        let trip = kept(what, &to_picture(n, part, more), 0);
        let content = content_of(&trip.bytes());
        assert_eq!(content.matches("<draw:glue-point ").count(), usize::try_from(n).unwrap(), "{what}: {content}");
        assert!(content.contains(&format!(r#"draw:start-glue-point="{}""#, part + 4)), "{what}: {content}");
        assert!(content.find("<draw:glue-point ") > content.find("<draw:image "), "{what}: a point before the image is none to LibreOffice");
    }
    let content = content_of(&Trip::of(&to_picture(6, 4, "")).bytes());
    assert!(
        content.contains(r#"<draw:glue-point draw:id="8" svg:x="-0.5cm" svg:y="2.5cm""#),
        "a tenth of a share is a centimetre, from the middle: {content}"
    );
}

/// **The points of a picture of the file are written again when they change**: a point added in the session has its element beside the others, and a connector glued to it names it.
#[test]
fn a_point_added_to_a_picture_of_the_file_is_an_element_too() {
    let trip = Trip::of(&to_picture(5, 4, ""));
    let mut s = trip.open();
    run(&mut s, "shape.move", json!({ "ids": [6], "dx": 0.5, "dy": 0.0 }));
    let added = run(&mut s, "sheet.add_row", json!({ "id": 6, "section": "Connections" }));
    run(&mut s, "sheet.set_cell", json!({ "id": 6, "cell": "Connections.X6", "formula": "1.5" }));
    let edited = s.document().unwrap().clone();
    run(&mut s, "file.save", json!({}));
    let content = content_of(&trip.bytes());
    assert_eq!(content.matches("<draw:glue-point ").count(), 6, "{added}: {content}");
    assert_eq!(differences(&edited, &trip.after()), Vec::<String>::new());
}

/// The file of `trip` with the text `from` of its part `part` put as `to`, read again: what a file that lost it would give.
fn without(trip: &Trip, part: &str, from: &str, to: &str) -> Document {
    let bytes = trip.bytes();
    let names = ["content.xml", "styles.xml", "meta.xml", "settings.xml", DATA];
    let mut files: Vec<(String, Vec<u8>)> = names.iter().filter_map(|name| Some(((*name).to_owned(), part_bytes(&bytes, name)?))).collect();
    let held = files.iter_mut().find(|(name, _)| name == part).expect("the part");
    let text = String::from_utf8(std::mem::take(&mut held.1)).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from} is in {text}");
    held.1 = text.replace(from, to).into_bytes();
    read_back(&package("application/vnd.oasis.opendocument.graphics", files)).0
}

/// **What the file does not hold is a difference the check of a save finds**: a row taken out of DiaCraft's data, one that names another shape there, and the glue taken out of the element of the line.
#[test]
fn a_connection_that_is_not_in_the_file_is_found_by_the_check() {
    let trip = kept("an end on a guide", &glued(&[begin((4, "PinX", 0)), end((2, "PinX", 3))], &[guide(true)]), 1);
    let found = |doc: &Document| differences(&trip.before, doc);
    for (what, part, from, to) in [
        ("the row", DATA, ":connect ", ":nothing "),
        ("the shape it names", DATA, " to=\"4\"", " to=\"1\""),
        ("the end", "content.xml", " draw:end-shape=\"", " lost=\""),
    ] {
        assert!(!found(&without(&trip, part, from, to)).is_empty(), "{what} is missed");
    }
}

/// **A formula of a glued end that is not the glue's own is the drawing's**: an end that stands where the pin of the shape it is glued to is follows the shape in the file opened again, and after a
/// save of the shape moved.
#[test]
fn an_end_that_follows_the_pin_of_its_shape_by_a_formula_keeps_the_formula() {
    let begin_at = [("BeginX", "4", "Sheet.1!PinX"), ("BeginY", "5", "Sheet.1!PinY")];
    let end_at = [("EndX", "6", "PAR(PNT(Sheet.2!PinX,Sheet.2!PinY))"), ("EndY", "8", "PAR(PNT(Sheet.2!PinX,Sheet.2!PinY))")];
    let line = connector_with(&[begin_at, end_at].concat());
    let bytes = drawing(&[rect(1, 4.0, 5.0), rect(2, 6.0, 8.0), line], &[begin((1, "PinX", 3)), end((2, "PinX", 3))]);
    let trip = kept("the pins of two shapes", &bytes, 0);
    let (mut first, mut again) = (trip.first(), trip.open());
    for s in [&mut first, &mut again] {
        run(s, "shape.move", json!({ "ids": [1], "dx": -1.0, "dy": 0.5 }));
    }
    run(&mut again, "file.save", json!({}));
    let saved = trip.open();
    for s in [&first, &again, &saved] {
        let doc = s.document().unwrap();
        let line = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 3).unwrap();
        for (name, _, formula) in begin_at.iter().chain(&end_at) {
            assert_eq!(line.sheet.cell(name).and_then(|cell| cell.formula.text()), Some(*formula), "{name}");
        }
    }
    assert_eq!(differences(first.document().unwrap(), saved.document().unwrap()), Vec::<String>::new());
}

/// **The formula of an end glued to the whole of a shape is the drawing's, and so is that of an end on a point called by its name**: no element says either, so DiaCraft's data holds them with the triggers of
/// the ends. The connector goes on walking round its shape in the file opened again, and after a save of the shape moved.
#[test]
fn an_end_that_walks_round_its_shape_and_one_on_a_named_point_keep_their_formulas() {
    let walks = "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)";
    let named = "PAR(PNT(Sheet.5!Connections.Top.X,Sheet.5!Connections.Top.Y))";
    let ends = [("BeginX", "4", walks), ("BeginY", "5", walks), ("EndX", "6", named), ("EndY", "8", named)];
    let triggers = [("BegTrigger", "_XFTRIGGER(Sheet.1!EventXFMod)"), ("EndTrigger", "_XFTRIGGER(Sheet.5!EventXFMod)")];
    let cells: String = triggers.iter().map(|(name, formula)| format!(r#"<Cell N="{name}" V="2" F="{formula}"/>"#)).collect();
    let line = connector_with(&ends).replace(r#"<Cell N="ObjType""#, &(cells + r#"<Cell N="ObjType""#));
    let point = r#"<Section N="Connection"><Row T="Connection" N="Top"><Cell N="X" V="0.5"/><Cell N="Y" V="0.25"/><Cell N="DirX" V="0"/><Cell N="DirY" V="0"/><Cell N="Type" V="0"/></Row></Section><Text>"#;
    let to = rect(5, 6.5, 8.25).replace("<Text>", point);
    let bytes = drawing(&[rect(1, 3.0, 5.0), to, line], &[begin((1, "PinX", 3)), end((5, "Connections.Top.X", 100))]);
    let trip = kept("a whole shape and a named point", &bytes, 0);
    let formulas = |doc: &Document| -> Vec<Option<String>> {
        let line = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 3).unwrap();
        let names = ends.iter().map(|(name, ..)| *name).chain(triggers.iter().map(|(name, _)| *name));
        names.map(|name| line.sheet.cell(name).and_then(|cell| cell.formula.text()).map(str::to_owned)).collect()
    };
    let wanted: Vec<Option<String>> =
        ends.iter().map(|(.., formula)| *formula).chain(triggers.iter().map(|(_, formula)| *formula)).map(|f| Some(f.to_owned())).collect();
    assert_eq!(formulas(&trip.after()), wanted);
    let (mut first, mut again) = (trip.first(), trip.open());
    for s in [&mut first, &mut again] {
        run(s, "shape.move", json!({ "ids": [1], "dx": -1.0, "dy": 0.5 }));
    }
    run(&mut again, "file.save", json!({}));
    let saved = trip.open();
    assert_eq!((formulas(first.document().unwrap()), formulas(saved.document().unwrap())), (wanted.clone(), wanted));
    assert_eq!(differences(first.document().unwrap(), saved.document().unwrap()), Vec::<String>::new());
}

/// **The end that another program moved is where the file has it**: a formula held for the place it had says nothing of the new one, and the glue is the file's.
#[test]
fn an_end_that_walks_round_its_shape_is_where_another_program_put_it() {
    let walks = "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)";
    let line = connector_with(&[("BeginX", "4", walks), ("BeginY", "5", walks)]);
    let trip = kept("a whole shape", &drawing(&[rect(1, 3.0, 5.0), rect(2, 7.0, 8.0), line], &[begin((1, "PinX", 3)), end((2, "PinX", 3))]), 0);
    let content = content_of(&trip.bytes());
    let was = r#"svg:x1="10.16cm""#;
    assert_eq!(content.matches(was).count(), 1, "{content}");
    let read = trip.with_part("content.xml", content.replace(was, r#"svg:x1="7.62cm""#));
    assert!((super::value(&read, 3, "BeginX") - 3.0).abs() < 1e-9, "{}", super::value(&read, 3, "BeginX"));
    assert_eq!(rows(&read), rows(&trip.before));
}
