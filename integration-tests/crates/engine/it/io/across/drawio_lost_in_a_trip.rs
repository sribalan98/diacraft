//! What a drawing says after a trip through a `.drawio` file: each shape and connector looks as it did, in DiaCraft and in draw.io, or the save counts what it left out
//! (M-OUT-WARN). The files are composed here.

use std::sync::Arc;

use diacraft_doc::{Connect, Connects};
use diacraft_engine::draw::DrawioSave;
use diacraft_testkit::build::{PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{attr, boxed, cell, flag, geometry_at, key_of, letter, lines, one_page, save};
use crate::support::opened::Opened;
use crate::{blank_session, run};

/// A draw.io file of one page, 850 by 1100 px, that holds `cells`, opened.
fn opened_from(cells: &str) -> Opened {
    let file = format!(
        concat!(
            r#"<mxfile><diagram id="a" name="Page-1"><mxGraphModel page="1" pageWidth="850" pageHeight="1100"><root>"#,
            r#"<mxCell id="0"/><mxCell id="1" parent="0"/>{}</root></mxGraphModel></diagram></mxfile>"#
        ),
        cells
    );
    Opened::file("a.drawio", file.as_bytes())
}

/// A vertex of that page, 80 by 60 px, with `style` and the text `text`.
fn vertex(style: &str, text: &str) -> String {
    format!(
        r#"<mxCell id="2" value="{text}" style="{style}" vertex="1" parent="1"><mxGeometry x="200" y="100" width="80" height="60" as="geometry"/></mxCell>"#
    )
}

/// A negative spacing lets a label run past its box: opened and saved with no edit, the cell says it still.
#[test]
fn a_label_with_negative_spacing_keeps_it() {
    let file = opened_from(&vertex("rounded=0;spacingLeft=-80;spacingRight=-80;", "A label wider than its box"));
    let (xml, saved) = save(file.doc());
    let left = key_of(&xml, "s1", "spacingLeft").and_then(|v| v.parse::<f64>().ok()).unwrap_or_default();
    assert!(left < -70.0, "spacingLeft is {left}, with the notes {:?}", saved.written.notes);
}

/// A one-dimensional shape `id` from (1, `y`) to (3, `y`), glued at neither end, with the plain line and fill of the tests.
fn line_shape(id: u32, y: f64) -> ShapeBuilder {
    boxed(id, 2.0, y, 2.0, 1.0).cell("BeginX", "1").cell("BeginY", &y.to_string()).cell("EndX", "3").cell("EndY", &y.to_string())
}

/// A bus of two parallel lines, each an outline of its own: one edge has one route, so both are drawn by a cell that can hold them, or the loss is counted.
#[test]
fn a_one_dimensional_shape_of_two_lines_does_not_lose_one_without_a_word() {
    let first = lines(line_shape(1, 5.0), 0, &[(0.0, 0.25), (2.0, 0.25)]);
    let bus = lines(first, 1, &[(0.0, 0.75), (2.0, 0.75)]);
    let (xml, saved) = save(&one_page(letter().shape(bus)));
    let written = cell(&xml, "s1");
    assert!(!written.contains(r#"edge="1""#) || !saved.written.notes.is_empty(), "one line of the two, and no note: {written}");
}

/// `page` with a shape 2 away from shape 1 and the end of shape 1 glued to it, saved.
fn saved_with_the_end_of_the_first_glued(page: PageBuilder) -> (String, DrawioSave) {
    let mut doc = one_page(page.shape(boxed(2, 5.0, 5.0, 1.0, 1.0)));
    let end = Connect {
        from_sheet: 1,
        from_cell: Some("EndX".into()),
        from_part: Some(12),
        to_sheet: 2,
        to_cell: Some("PinX".into()),
        to_part: Some(3),
        ..Connect::default()
    };
    Arc::make_mut(doc.pages.get_mut(0).expect("a page")).connects = Connects::from_vec(vec![end]);
    save(&doc)
}

/// The same bus with an end glued is an edge, which has one route: the line it leaves out is counted.
#[test]
fn a_glued_connector_of_two_lines_is_an_edge_and_the_line_left_out_is_counted() {
    let first = lines(line_shape(1, 5.0), 0, &[(0.0, 0.25), (2.0, 0.25)]);
    let bus = lines(first, 1, &[(0.0, 0.75), (2.0, 0.75)]);
    let (xml, saved) = saved_with_the_end_of_the_first_glued(letter().shape(bus));
    assert!(cell(&xml, "s1").contains(r#"edge="1""#), "{}", cell(&xml, "s1"));
    let joined = saved.written.notes.iter().find(|note| note.class == "drawio_write_runs_joined").map(|note| note.count);
    assert_eq!(joined, Some(1), "{:?}", saved.written.notes);
}

/// A pie slice is one-dimensional, and its outline of an arc and two lines closes on itself: it is filled as it is on the page.
#[test]
fn a_closed_outline_with_an_arc_keeps_its_fill() {
    let slice = geometry_at(
        line_shape(1, 5.0),
        0,
        &[
            ("MoveTo", &[("X", 0.0), ("Y", 0.5)]),
            ("LineTo", &[("X", 2.0), ("Y", 0.0)]),
            ("ArcTo", &[("X", 2.0), ("Y", 1.0), ("A", 0.2)]),
            ("LineTo", &[("X", 0.0), ("Y", 0.5)]),
        ],
    );
    let (xml, saved) = save(&one_page(letter().shape(slice)));
    let fill = key_of(&xml, "s1", "fillColor");
    assert!(fill.as_deref().is_some_and(|colour| colour.starts_with('#')), "fillColor is {fill:?}, with the notes {:?}", saved.written.notes);
}

/// An upright bow with a block of text in the middle of it, turned so that the text is level on the page: 1 in wide, 0.3 in high, about (3, 5).
fn upright_bow() -> PageBuilder {
    let upright = std::f64::consts::FRAC_PI_2;
    let turned = boxed(1, 3.0, 5.0, 2.0, 1.0)
        .cell("Angle", &upright.to_string())
        .cell("BeginX", "3")
        .cell("BeginY", "4")
        .cell("EndX", "3")
        .cell("EndY", "6")
        .cell("TxtWidth", "1")
        .cell("TxtHeight", "0.3")
        .cell("TxtPinX", "1")
        .cell("TxtPinY", "0.5")
        .cell("TxtLocPinX", "0.5")
        .cell("TxtLocPinY", "0.15")
        .cell("TxtAngle", &(-upright).to_string())
        .text("Level");
    letter().shape(geometry_at(turned, 0, &[("MoveTo", &[("X", 0.0), ("Y", 0.5)]), ("ArcTo", &[("X", 2.0), ("Y", 0.5), ("A", 0.4)])]))
}

/// An upright one-dimensional shape is written as a cell that is not turned: its label, level on the page, is level in the cell.
#[test]
fn a_level_label_on_an_upright_curve_stays_level() {
    let (xml, _) = save(&one_page(upright_bow()));
    assert_eq!(key_of(&xml, "s1", "rotation"), None, "the cell is not turned: {}", cell(&xml, "s1"));
    assert_ne!(key_of(&xml, "s1", "horizontal").as_deref(), Some("0"), "{}", cell(&xml, "s1"));
}

/// The cell that is not turned is not the shape's own frame: its spacing puts the label where the block of text lies on the page.
#[test]
fn the_label_of_an_upright_curve_is_laid_out_where_its_block_of_text_lies() {
    let (xml, _) = save(&one_page(upright_bow()));
    let written = cell(&xml, "s1");
    let geometry = &written[written.find("<mxGeometry").expect("a geometry")..];
    let of_box = |name: &str| attr(geometry, name).and_then(|v| v.parse::<f64>().ok()).expect("a number of the box");
    let spacing = |key: &str| key_of(&xml, "s1", key).and_then(|v| v.parse::<f64>().ok()).expect("a spacing");
    let area = [
        of_box("x") + spacing("spacingLeft"),
        of_box("y") + spacing("spacingTop"),
        of_box("x") + of_box("width") - spacing("spacingRight"),
        of_box("y") + of_box("height") - spacing("spacingBottom"),
    ];
    // The block, in px from the top left of a page 11 in high.
    let block = [250.0, 585.0, 350.0, 615.0];
    assert!(area.iter().zip(block).all(|(a, b)| (a - b).abs() < 0.05), "the label area is {area:?}: {written}");
}

/// An outline with neither line nor fill draws nothing but its text, glued or not: the file draws no line for it.
#[test]
fn an_outline_that_paints_nothing_is_not_saved_as_a_painted_line() {
    let unpainted = || {
        let outline = lines(line_shape(1, 5.0), 0, &[(0.0, 0.0), (1.0, 1.0), (2.0, 0.0), (0.0, 0.0)]);
        letter().shape(flag(flag(outline, 0, "NoLine"), 0, "NoFill").text("Label"))
    };
    let (free, _) = save(&one_page(unpainted()));
    let (glued, _) = saved_with_the_end_of_the_first_glued(unpainted());
    for xml in [free, glued] {
        assert_eq!(key_of(&xml, "s1", "strokeColor").as_deref(), Some("none"), "{}", cell(&xml, "s1"));
    }
}

/// A connector follows the line that it shows, not a section of its geometry that has no line.
#[test]
fn a_section_with_no_line_is_not_the_route_of_a_connector() {
    let hidden_bend = flag(lines(line_shape(1, 5.0), 0, &[(0.0, 0.5), (1.0, 1.0), (2.0, 0.5)]), 0, "NoLine");
    let shape = lines(flag(hidden_bend, 0, "NoFill"), 1, &[(0.0, 0.5), (2.0, 0.5)]);
    let (xml, _) = save(&one_page(letter().shape(shape)));
    let written = cell(&xml, "s1");
    assert!(written.contains(r#"edge="1""#) && !written.contains(r#"as="points""#), "{written}");
}

/// Two sections of which the second goes on where the first ends draw one line: it is one edge, with each of its bends, and nothing is counted as left out.
#[test]
fn a_line_in_two_sections_is_saved_as_one_edge_with_its_bend() {
    let bent = || {
        let first = lines(line_shape(1, 5.0), 0, &[(0.0, 0.5), (1.0, 1.0)]);
        letter().shape(lines(first, 1, &[(1.0, 1.0), (2.0, 0.5)]).text("Note"))
    };
    let free = save(&one_page(bent()));
    let glued = saved_with_the_end_of_the_first_glued(bent());
    for (xml, saved) in [free, glued] {
        let written = cell(&xml, "s1");
        assert!(written.contains(r#"edge="1""#) && written.contains(r#"<mxPoint x="200" y="550"/>"#), "{written}");
        assert!(!saved.written.notes.iter().any(|note| note.class == "drawio_write_runs_joined"), "{:?}", saved.written.notes);
    }
}

/// A shape with no width and no height may draw lines outside its frame: its cell has the room of what it draws, or the loss is counted.
#[test]
fn a_shape_whose_lines_run_outside_an_empty_frame_does_not_vanish_without_a_word() {
    let star = lines(boxed(1, 4.0, 5.0, 0.0, 0.0), 0, &[(-1.0, 0.0), (1.0, 0.0)]);
    let (xml, saved) = save(&one_page(letter().shape(star)));
    let written = cell(&xml, "s1");
    assert!(!written.contains(r#"width="0" height="0""#) || !saved.written.notes.is_empty(), "a cell of no size, and no note: {written}");
}

/// An edge of a GraphML file runs through its bend in straight, slanted legs: it is saved as such an edge, and not as one with right angles.
#[test]
fn a_connector_with_slanted_legs_is_not_saved_as_a_right_angle_one() {
    let node = |id: &str, x: u32, y: u32| {
        format!(r#"<node id="{id}"><data key="ng"><y:ShapeNode><y:Geometry x="{x}" y="{y}" width="60" height="30"/></y:ShapeNode></data></node>"#)
    };
    let file = format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml">"#,
            r#"<key id="ng" for="node" yfiles.type="nodegraphics"/><key id="eg" for="edge" yfiles.type="edgegraphics"/><graph edgedefault="directed">{}{}"#,
            r#"<edge source="a" target="b"><data key="eg"><y:PolyLineEdge><y:Path sx="0" sy="0" tx="0" ty="0"><y:Point x="200" y="150"/></y:Path></y:PolyLineEdge></data></edge>"#,
            "</graph></graphml>"
        ),
        node("a", 0, 0),
        node("b", 400, 20)
    );
    let graph = Opened::file("graph.graphml", file.as_bytes());
    let (xml, _) = save(graph.doc());
    let line = format!("s{}", graph.connectors()[0]);
    assert_ne!(key_of(&xml, &line, "edgeStyle").as_deref(), Some("orthogonalEdgeStyle"), "{}", cell(&xml, &line));
}

/// A shape of a draw.io library that DiaCraft shows as a rectangle goes back by its name, turned as the file had it.
#[test]
fn a_library_shape_turned_by_its_direction_goes_back_turned() {
    let file = opened_from(&vertex("ellipse;shape=cloud;direction=south;", "Cloud"));
    let (xml, saved) = save(file.doc());
    assert_eq!(key_of(&xml, "s1", "shape").as_deref(), Some("cloud"), "the name goes back");
    assert_eq!(key_of(&xml, "s1", "direction").as_deref(), Some("south"), "with the notes {:?}", saved.written.notes);
}

/// The ids of the cells of the file `xml` in the order draw.io draws them, page after page.
pub(crate) fn drawing_order(xml: &str) -> Vec<String> {
    // Every page is a tree of its own, with its own cells `0` and `1`.
    xml.split("<diagram ").skip(1).flat_map(order_of_a_page).collect()
}

/// The ids of the cells of one page in the order draw.io draws them: a cell, then the cells it is the parent of, each in the file's order.
fn order_of_a_page(xml: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut wrapper = None;
    for piece in xml.split('<') {
        let read = |name: &str| piece.split_once(&format!(" {name}=\"")).and_then(|(_, rest)| rest.split_once('"')).map(|(v, _)| v.to_owned());
        if piece.starts_with("object ") || piece.starts_with("UserObject ") {
            // The wrapper holds the id of its cell.
            wrapper = read("id");
        } else if piece.starts_with("mxCell ") {
            cells.push((wrapper.take().or_else(|| read("id")).unwrap_or_default(), read("parent").unwrap_or_default()));
        }
    }
    let mut order = Vec::new();
    let mut waiting = vec!["0".to_owned()];
    while let Some(id) = waiting.pop() {
        waiting.extend(cells.iter().rev().filter(|(_, parent)| *parent == id).map(|(child, _)| child.clone()));
        order.push(id);
    }
    order
}

/// A filled container stands behind the shapes it holds: draw.io draws its cell before theirs, whatever layers the shapes are on.
#[test]
fn a_filled_container_is_drawn_behind_its_members() {
    let mut s = blank_session();
    let member = run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]] }))["id"].as_u64().unwrap();
    let container = run(&mut s, "container.add", json!({ "ids": [member], "page": 1, "heading": "Box" }))["id"].as_u64().unwrap();
    run(&mut s, "shape.format", json!({ "ids": [container], "fill": "#ddddff" }));
    let (xml, _) = save(s.document().unwrap());
    let order = drawing_order(&xml);
    let place = |id: u64| order.iter().position(|cell| *cell == format!("s{id}")).unwrap_or_else(|| panic!("no cell s{id}: {xml}"));
    assert!(place(container) < place(member), "the container covers its member: {order:?}");
}
