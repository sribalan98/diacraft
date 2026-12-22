//! What a draw.io cell holds is drawn over the cell's own figure, as draw.io draws it: when the file is opened, after a save in each format, and when its XML is pasted.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeType, Value};
use diacraft_engine::Session;
use diacraft_engine::external::Kind;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_paste::{model, paste, shapes_of};
use crate::io::formats::drawiofile::drawio_save_shapes::{reopen, save};
use crate::support::native_common::Dir;
use crate::support::odg_build::content_of;
use crate::{blank_session, run};

/// Pixels of the picture to one of the file's, whose page is drawn at 60 to the inch.
const SCALE: f64 = 0.6;

const BLUE: [u8; 3] = [0xDA, 0xE8, 0xFC];
const GREEN: [u8; 3] = [0x00, 0x80, 0x00];
const RED: [u8; 3] = [0xFF, 0x00, 0x00];
const WHITE: [u8; 3] = [0xFF, 0xFF, 0xFF];

/// A page with a cell that holds others: what it is, its cells, and the colour of the picture at some points, in px of the file.
struct Case {
    what: &'static str,
    cells: String,
    want: Vec<(At, [u8; 3])>,
}

type At = (f64, f64);

/// A vertex `id` in `parent` with `style`, the label `value` and the box (`x`, `y`, `w`, `h`) in its parent's coordinates.
fn labelled(id: &str, parent: &str, style: &str, value: &str, (x, y, w, h): (f64, f64, f64, f64)) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// As [`labelled`], with no label.
fn vtx(id: &str, parent: &str, style: &str, frame: (f64, f64, f64, f64)) -> String {
    labelled(id, parent, style, "", frame)
}

/// A blue cell of `style` at (100, 100), 300 by 200 px, that holds a green one.
fn holding(what: &'static str, style: &str) -> Case {
    let cells = [
        vtx("g", "1", &format!("{style}fillColor=#dae8fc;"), (100.0, 100.0, 300.0, 200.0)),
        vtx("c", "g", "fillColor=#008000;", (120.0, 80.0, 60.0, 40.0)),
    ];
    Case { what, cells: cells.concat(), want: vec![((250.0, 200.0), GREEN), ((180.0, 200.0), BLUE)] }
}

/// A blue table of one row, whose second cell is green.
fn table() -> Case {
    let cells = [
        vtx("t", "1", "shape=table;startSize=0;container=1;collapsible=0;childLayout=tableLayout;fillColor=#dae8fc;", (100.0, 100.0, 300.0, 100.0)),
        vtx(
            "r",
            "t",
            "shape=tableRow;horizontal=0;startSize=0;collapsible=0;top=0;left=0;bottom=0;right=0;fillColor=#dae8fc;",
            (0.0, 0.0, 300.0, 50.0),
        ),
        vtx("a", "r", "shape=partialRectangle;connectable=0;fillColor=none;", (0.0, 0.0, 150.0, 50.0)),
        vtx("b", "r", "shape=partialRectangle;connectable=0;fillColor=#008000;", (150.0, 0.0, 150.0, 50.0)),
    ];
    Case { what: "a table", cells: cells.concat(), want: vec![((325.0, 125.0), GREEN), ((175.0, 125.0), BLUE), ((250.0, 175.0), BLUE)] }
}

/// A blue shape with a green port half inside its right side.
fn port() -> Case {
    let port = "<mxCell id=\"p\" value=\"\" style=\"fillColor=#008000;\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"1\" y=\"0.5\" width=\"40\" height=\"40\" relative=\"1\" as=\"geometry\"><mxPoint x=\"-20\" y=\"-20\" as=\"offset\"/></mxGeometry></mxCell>";
    let cells = [vtx("g", "1", "fillColor=#dae8fc;", (100.0, 100.0, 300.0, 200.0)), port.to_owned()];
    Case { what: "a shape with a port", cells: cells.concat(), want: vec![((390.0, 200.0), GREEN), ((410.0, 200.0), GREEN), ((250.0, 200.0), BLUE)] }
}

/// A red PNG of 8 by 8 pixels as draw.io holds one in a style.
fn red_picture() -> String {
    use base64::Engine as _;
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 8, 8);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&RED.repeat(64)).unwrap();
    writer.finish().unwrap();
    format!("data:image/png,{}", base64::engine::general_purpose::STANDARD.encode(out))
}

/// The cells that hold others, or a picture, in each way a file has.
fn cases() -> Vec<Case> {
    let swimlane = [
        vtx("g", "1", "swimlane;startSize=30;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;", (100.0, 100.0, 300.0, 200.0)),
        vtx("c", "g", "fillColor=#008000;", (120.0, 80.0, 60.0, 40.0)),
    ];
    let nested = [
        vtx("a", "1", "container=1;fillColor=#dae8fc;", (100.0, 100.0, 400.0, 300.0)),
        vtx("b", "a", "container=1;fillColor=#ff0000;", (50.0, 50.0, 300.0, 200.0)),
        vtx("c", "b", "fillColor=#008000;", (50.0, 50.0, 200.0, 100.0)),
    ];
    let label = format!("shape=label;imageAlign=left;imageWidth=100;imageHeight=100;fillColor=#dae8fc;image={};", red_picture());
    let label = vtx("g", "1", &label, (100.0, 100.0, 300.0, 200.0));
    let label_holding = [label.clone(), vtx("c", "g", "fillColor=#008000;", (40.0, 90.0, 20.0, 20.0))];
    let image = format!("shape=image;imageAspect=0;image={};", red_picture());
    let image = [vtx("g", "1", &image, (100.0, 100.0, 300.0, 200.0)), vtx("c", "g", "fillColor=#008000;", (120.0, 80.0, 60.0, 40.0))];
    vec![
        holding("a container", "container=1;"),
        holding("a shape that is no container", ""),
        holding("a rounded container", "rounded=1;container=1;"),
        holding("an ellipse", "ellipse;container=1;"),
        holding("a hexagon", "shape=hexagon;perimeter=hexagonPerimeter2;container=1;"),
        table(),
        port(),
        Case { what: "a swimlane", cells: swimlane.concat(), want: vec![((250.0, 200.0), GREEN), ((180.0, 200.0), BLUE)] },
        Case { what: "nested", cells: nested.concat(), want: vec![((120.0, 250.0), BLUE), ((170.0, 250.0), RED), ((300.0, 250.0), GREEN)] },
        Case { what: "a label", cells: label, want: vec![((150.0, 200.0), RED), ((350.0, 200.0), BLUE)] },
        Case {
            what: "a label that holds a shape",
            cells: label_holding.concat(),
            want: vec![((150.0, 200.0), GREEN), ((120.0, 200.0), RED), ((350.0, 200.0), BLUE)],
        },
        Case { what: "a picture that holds a shape", cells: image.concat(), want: vec![((250.0, 200.0), GREEN), ((150.0, 200.0), RED)] },
    ]
}

/// A file of one US Letter page with `cells` on its first layer.
fn file_of(cells: &str) -> String {
    mxfile(&[plain_page("P", cells)])
}

/// The colour the first page of `doc` has at each of `points`, in px of the file.
fn colours(doc: &Document, points: impl IntoIterator<Item = At>) -> Vec<[u8; 3]> {
    let page = doc.first_foreground_page().expect("a page").id;
    let view = diacraft_render::View::fit_page(doc, page, 60.0).unwrap();
    let mut renderer = diacraft_render::Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let out = renderer.render(doc, page, &view);
    let at = |(x, y): At| {
        let (column, row) = ((x * SCALE) as usize, (y * SCALE) as usize);
        let start = (row * view.width as usize + column) * 4;
        [out.rgba_premul[start], out.rgba_premul[start + 1], out.rgba_premul[start + 2]]
    };
    points.into_iter().map(at).collect()
}

/// What is wrong with the picture of `doc`, when it has not the colours `case` wants.
fn wrong(doc: &Document, case: &Case, when: &str) -> Option<String> {
    let want: Vec<[u8; 3]> = case.want.iter().map(|(_, colour)| *colour).collect();
    let got = colours(doc, case.want.iter().map(|(at, _)| *at));
    (got != want).then(|| format!("{}, {when}: {got:?} is not {want:?}", case.what))
}

/// Holds the picture of `doc` to the colours `case` wants.
fn assert_drawn(doc: &Document, case: &Case, when: &str) {
    assert_eq!(wrong(doc, case, when), None);
}

/// Holds every group of `shapes`, at any depth, to a `DisplayMode` 1 in its own sheet, and every other shape to none; gives how many groups there are.
fn assert_order_is_said<'a>(shapes: impl IntoIterator<Item = &'a Arc<Shape>>, what: &str) -> usize {
    let mut groups = 0;
    for shape in shapes {
        let own = shape.sheet.cells.get("DisplayMode").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
        let group = shape.kind == ShapeType::Group;
        assert_eq!(own, group.then_some(1.0), "{what}: shape {}", shape.id);
        groups += usize::from(group) + assert_order_is_said(shape.children.iter(), what);
    }
    groups
}

fn first_page(doc: &Document) -> impl Iterator<Item = &Arc<Shape>> {
    doc.first_foreground_page().expect("a page").shapes.iter()
}

/// How many of `colours` are those of black words.
fn words(colours: Vec<[u8; 3]>) -> usize {
    colours.iter().filter(|colour| colour.iter().all(|part| *part < 0x40)).count()
}

/// The points a px apart of the box (`x`, `y`, `w`, `h`).
fn points((x, y, w, h): (u32, u32, u32, u32)) -> impl Iterator<Item = At> {
    (0..w).flat_map(move |dx| (0..h).map(move |dy| (f64::from(x + dx), f64::from(y + dy))))
}

#[test]
fn what_a_cell_holds_is_drawn_over_it_when_opened_and_after_a_save() {
    // Every case is drawn before any is judged, so that a failure names them all.
    let all = cases().into_iter().flat_map(|case| {
        let opened = reopen(&file_of(&case.cells));
        let (xml, _) = save(&opened);
        [wrong(&opened, &case, "opened"), wrong(&reopen(&xml), &case, "saved and opened again")]
    });
    let wrong: Vec<String> = all.flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The drawing of `case` opened in the window's way and saved as `name` in `dir`.
fn saved_as(case: &Case, dir: &Dir, name: &str) -> String {
    let mut session = Session::isolated();
    run(&mut session, "file.open", json!({"path": dir.write("case.drawio", file_of(&case.cells).as_bytes())}));
    let path = dir.path(name);
    run(&mut session, "file.save_as", json!({"path": path, "force": true}));
    path
}

#[test]
fn a_vsdx_save_says_the_order_on_each_group() {
    for case in cases() {
        let dir = Dir::new();
        let mut session = Session::isolated();
        run(&mut session, "file.open", json!({"path": saved_as(&case, &dir, "case.vsdx")}));
        let doc = session.document().unwrap();
        assert!(assert_order_is_said(first_page(doc), case.what) > 0, "{}: a group", case.what);
        assert_drawn(doc, &case, "through a VSDX drawing");
    }
}

/// The names of the styles of `content` that mark the figure a group draws itself.
fn face_styles(content: &str) -> Vec<&str> {
    let styles = content.split("<style:style ").skip(1).map(|rest| rest.split("</style:style>").next().unwrap());
    styles.filter(|style| style.contains("diacraft:face=\"1\"")).filter_map(|style| attribute(style, "style:name")).collect()
}

/// The value of the attribute `name` in `text`, the first one.
fn attribute<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.split(&format!("{name}=\"")).nth(1)?.split('"').next()
}

#[test]
fn an_odg_save_puts_the_own_figure_of_a_group_first_in_it() {
    for case in cases() {
        let dir = Dir::new();
        let path = saved_as(&case, &dir, "case.odg");
        let content = content_of(&std::fs::read(&path).unwrap());
        let faces = face_styles(&content);
        let groups: Vec<&str> = content.split("<draw:g ").chain(content.split("<draw:g>")).skip(1).collect();
        let groups: Vec<&str> = groups.into_iter().filter(|rest| !rest.starts_with("<?xml")).collect();
        assert!(!groups.is_empty() && !faces.is_empty(), "{}: groups with figures of their own", case.what);
        for group in groups {
            let first = group.split("<draw:").skip(1).find(|element| !element.starts_with("glue-point")).expect("a member");
            let style = attribute(first, "draw:style-name").unwrap_or_default();
            assert!(faces.contains(&style), "{}: the group's own figure is its first member: {first:.200}", case.what);
        }
        let mut session = Session::isolated();
        run(&mut session, "file.open", json!({"path": path}));
        assert_drawn(session.document().unwrap(), &case, "through an OpenDocument drawing");
    }
}

#[test]
fn xml_pasted_as_text_says_the_order_on_each_group_too() {
    for case in cases() {
        let mut session = blank_session();
        let before = first_page(session.document().unwrap()).count();
        let ids = paste(&mut session, &shapes_of(Kind::Text, model(&case.cells).as_bytes()), json!({}));
        let doc = session.document().unwrap();
        let pasted: Vec<&Arc<Shape>> = first_page(doc).skip(before).collect();
        assert_eq!(pasted.len(), ids.len(), "{}", case.what);
        assert!(assert_order_is_said(pasted, case.what) > 0, "{}: a group", case.what);
    }
}

/// The picture of a label is a member of the shape, so it is drawn over the shape's words too. Where the two overlap the words are under the picture: a choice, since a group has one
/// place for its figure and its text together.
#[test]
fn the_words_of_a_label_are_under_its_picture_where_the_two_overlap() {
    let style = "shape=label;imageAlign=center;imageVerticalAlign=middle;imageWidth=60;imageHeight=60;align=center;verticalAlign=middle;fontSize=48;fontColor=#000000;fillColor=#dae8fc;";
    let drawn = |image: &str| {
        let cells = labelled("g", "1", &format!("{style}{image}"), "HHHHHHHH", (100.0, 100.0, 300.0, 200.0));
        reopen(&file_of(&cells))
    };
    // The picture is from (220, 170) to (280, 230); the points keep off its edges.
    let inside = || (0..50).flat_map(|x| (0..50).map(move |y| (225.0 + f64::from(x), 175.0 + f64::from(y))));
    assert!(words(colours(&drawn(""), inside())) > 100, "with no picture the words are there");
    let with_picture = drawn(&format!("image={};", red_picture()));
    assert!(colours(&with_picture, inside()).iter().all(|colour| *colour == RED), "the picture is whole");
    let beside = (0..80).flat_map(|x| (0..40).map(move |y| (110.0 + f64::from(x), 180.0 + f64::from(y))));
    assert!(words(colours(&with_picture, beside)) > 50, "beside the picture the words show");
}

#[test]
fn the_words_of_a_cell_are_under_what_it_holds_whether_it_is_a_container_or_a_plain_group() {
    let style = "fontSize=48;fontColor=#000000;align=center;verticalAlign=middle;";
    for kind in ["container=1;fillColor=#dae8fc;", "group;"] {
        let holder = labelled("g", "1", &format!("{kind}{style}"), "HHHHHHHH", (100.0, 100.0, 300.0, 200.0));
        let held = vtx("c", "g", "fillColor=#008000;strokeColor=none;", (110.0, 60.0, 80.0, 80.0));
        assert!(words(colours(&reopen(&file_of(&holder)), points((215, 165, 70, 70)))) > 100, "{kind}: alone, the cell shows its words there");
        let doc = reopen(&file_of(&format!("{holder}{held}")));
        assert!(colours(&doc, points((215, 165, 70, 70))).iter().all(|colour| *colour == GREEN), "{kind}: what it holds is whole");
        assert!(words(colours(&doc, points((110, 170, 90, 60)))) > 50, "{kind}: beside it the words show");
    }
}

#[test]
fn a_hidden_cell_stays_hidden_with_all_it_holds() {
    let hidden = vtx("g", "1", "container=1;fillColor=#dae8fc;", (100.0, 100.0, 300.0, 200.0)).replacen("<mxCell ", "<mxCell visible=\"0\" ", 1);
    let doc = reopen(&file_of(&format!("{hidden}{}", vtx("c", "g", "fillColor=#008000;", (120.0, 80.0, 60.0, 40.0)))));
    assert_eq!(assert_order_is_said(first_page(&doc), "a hidden container"), 1);
    assert!(colours(&doc, points((100, 100, 300, 200))).iter().all(|colour| *colour == WHITE), "nothing is drawn");
}

/// The style `label` as draw.io writes it puts the picture at the left and the words past it.
#[test]
fn the_words_of_the_label_style_are_beside_its_picture_and_all_there() {
    let drawn = |image: &str| {
        let style = format!("label;html=1;whiteSpace=wrap;fontSize=20;fontColor=#000000;fillColor=#dae8fc;{image}");
        colours(&reopen(&file_of(&labelled("g", "1", &style, "label", (100.0, 100.0, 160.0, 60.0)))), points((100, 100, 160, 60)))
    };
    let plain = words(drawn(""));
    let pictured = drawn(&format!("image={};", red_picture()));
    assert!(pictured.iter().filter(|colour| **colour == RED).count() > 1000, "the picture shows");
    assert!(plain > 50, "the words show with no picture");
    assert_eq!(words(pictured), plain, "and as many of their points beside the picture");
}
