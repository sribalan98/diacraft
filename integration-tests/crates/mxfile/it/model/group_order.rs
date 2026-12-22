//! A cell that holds others is a group that says it is drawn behind them, as draw.io draws it. The cell read here is the shape's own: every shape reads 2, its figure over its
//! members, from the root style.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType};

use crate::model::mapping_vectors::shapes_model::{S, close, only, read_cells, vtx};

/// A picture of one pixel, as draw.io holds one in a style.
const PICTURE: &str = "image=data:image/png,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

/// Holds `shape` and all it holds to the rule, and gives how many groups and how many other shapes there are.
fn counted(shape: &Arc<Shape>, what: &str) -> (usize, usize) {
    let group = shape.kind == ShapeType::Group;
    assert_eq!(S(shape).o("DisplayMode"), group.then_some(1.0), "{what}: shape {}", shape.id);
    assert_eq!(S(shape).has("DisplayMode"), group, "{what}: a shape that holds nothing has no order to say");
    shape
        .children
        .iter()
        .map(|member| counted(member, what))
        .fold((usize::from(group), usize::from(!group)), |sum, more| (sum.0 + more.0, sum.1 + more.1))
}

#[test]
fn every_cell_that_holds_others_says_it_is_drawn_behind_them() {
    let holding = |style: &str| [vtx("g", "1", style, 0.0, 0.0, 100.0, 100.0), vtx("m", "g", "", 10.0, 40.0, 10.0, 10.0)].concat();
    let table = [
        vtx("t", "1", "shape=table;startSize=0;container=1;childLayout=tableLayout;fillColor=#dae8fc", 0.0, 0.0, 100.0, 40.0),
        vtx("r1", "t", "shape=tableRow;horizontal=0;startSize=0", 0.0, 0.0, 100.0, 20.0),
        vtx("a", "r1", "shape=partialRectangle;connectable=0", 0.0, 0.0, 50.0, 20.0),
        vtx("b", "r1", "shape=partialRectangle;connectable=0", 50.0, 0.0, 50.0, 20.0),
        vtx("r2", "t", "shape=tableRow;horizontal=0;startSize=0", 0.0, 20.0, 100.0, 20.0),
        vtx("c", "r2", "shape=partialRectangle;connectable=0", 0.0, 0.0, 100.0, 20.0),
    ];
    let port = "<mxCell id=\"p\" value=\"\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"1\" y=\"0.5\" width=\"10\" height=\"10\" relative=\"1\" as=\"geometry\"/></mxCell>";
    let line = "<mxCell id=\"e\" edge=\"1\" parent=\"g\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"10\" y=\"10\" as=\"sourcePoint\"/><mxPoint x=\"50\" y=\"50\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    let nested = [vtx("a", "1", "", 0.0, 0.0, 100.0, 100.0), vtx("b", "a", "", 10.0, 10.0, 50.0, 50.0), vtx("c", "b", "", 10.0, 10.0, 10.0, 10.0)];
    let filled = vtx("g", "1", "fillColor=#dae8fc", 0.0, 0.0, 100.0, 100.0);
    let label = vtx("g", "1", &format!("shape=label;{PICTURE}"), 0.0, 0.0, 100.0, 100.0);
    for (what, cells, groups, others) in [
        ("a container", holding("container=1;fillColor=#dae8fc"), 1, 1),
        ("a filled shape that is no container", holding("fillColor=#dae8fc"), 1, 1),
        ("a shape with no fill", holding("fillColor=none"), 1, 1),
        ("a plain group", holding("group"), 1, 1),
        ("a swimlane", holding("shape=swimlane;startSize=30"), 1, 1),
        ("a shape of a library", holding("shape=some.library.frame"), 1, 1),
        ("a table, its rows and its cells", table.concat(), 3, 3),
        ("a shape with a port", format!("{filled}{port}"), 1, 1),
        ("a shape with a connector", format!("{filled}{line}"), 1, 1),
        ("nested groups", nested.concat(), 2, 1),
        ("a shape with a picture", label.clone(), 1, 1),
        ("a shape with a picture and a member", format!("{label}{}", vtx("m", "g", "", 60.0, 10.0, 10.0, 10.0)), 1, 2),
        ("a shape alone", filled.clone(), 0, 1),
        ("a shape of a library that a master draws", vtx("g", "1", "shape=mxgraph.flowchart.decision", 0.0, 0.0, 100.0, 60.0), 0, 1),
        ("a picture alone", vtx("g", "1", &format!("shape=image;{PICTURE}"), 0.0, 0.0, 100.0, 100.0), 0, 1),
    ] {
        assert_eq!(counted(&only(&read_cells(&cells)), what), (groups, others), "{what}");
    }
}

#[test]
fn v74_a_filled_container_says_the_order_on_its_own_sheet_and_the_open_says_nothing_of_it() {
    let cells = |visible: &str| {
        format!(
            "<mxCell id=\"c\" value=\"Box\" style=\"rounded=0;whiteSpace=wrap;html=1;container=1;fillColor=#dae8fc;\" vertex=\"1\" parent=\"1\"{visible}><mxGeometry x=\"40\" y=\"40\" width=\"200\" height=\"120\" as=\"geometry\"/></mxCell>{}",
            vtx("k", "c", "rounded=0;whiteSpace=wrap;html=1;fillColor=#f8cecc;", 60.0, 40.0, 80.0, 40.0)
        )
    };
    let read = read_cells(&cells(""));
    assert_eq!(counted(&only(&read), "a filled container"), (1, 1));
    assert!(read.report.warnings.is_empty(), "the order is draw.io's, and nothing is lost by it: {:?}", read.report.warnings);
    let root = read.doc.styles.iter().find(|style| style.id == 0).expect("the root style");
    let order = root.sheet.cells.get("DisplayMode").and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number);
    assert_eq!(order, Some(2.0), "the root style keeps its own");
    assert_eq!(counted(&only(&read_cells(&cells(" visible=\"0\""))), "a hidden container"), (1, 1));
}

#[test]
fn v74_a_group_cell_has_words_and_no_outline_to_draw_behind_its_members() {
    let group = "<mxCell id=\"g\" value=\"G\" style=\"group;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"0\" y=\"0\" width=\"100\" height=\"50\" as=\"geometry\"/></mxCell>";
    let cells = format!("{group}{}{}", vtx("a", "g", "", 0.0, 0.0, 40.0, 50.0), vtx("b", "g", "", 60.0, 0.0, 40.0, 50.0));
    let shape = only(&read_cells(&cells));
    assert_eq!(counted(&shape, "a group cell"), (1, 2));
    assert!(S(&shape).geo().is_empty(), "it draws no outline");
    assert_eq!(crate::model::text_vectors::text(&shape), "G");
}

#[test]
fn v76_a_label_with_a_picture_in_its_middle_is_a_group_behind_that_picture() {
    let style = format!(
        "shape=label;html=1;whiteSpace=wrap;fillColor=#dae8fc;{PICTURE};imageWidth=80;imageHeight=40;imageAlign=center;imageVerticalAlign=middle;align=center;verticalAlign=middle;spacingLeft=0;"
    );
    let shape = only(&read_cells(&vtx("p", "1", &style, 0.0, 0.0, 160.0, 60.0)));
    assert_eq!(counted(&shape, "a label with a picture"), (1, 1));
    let members = S(&shape).members();
    assert_eq!(members[0].kind, ShapeType::Foreign);
    for (cell, want) in [("Width", 0.8), ("Height", 0.4), ("PinX", 0.8), ("PinY", 0.3)] {
        close(S(&members[0]).n(cell), want, cell);
    }
}
