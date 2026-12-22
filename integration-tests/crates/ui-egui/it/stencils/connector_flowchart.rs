//! In each of the four states the specification observed, choosing the Connector tool makes nothing,
//! and a drag between two places 80 mm apart makes one connector between them with 8 pt text on the layer Connector, routed as the page says, with a solid line, no line end at its begin
//! and a solid arrowhead at its end. The tool does the same whatever stencils are open or on view.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use egui::Modifiers;
use serde_json::json;

use crate::edit::text::editing::{drag_with, edit_window, shape_ids};
use crate::stencils::stencil_files::click_title;
use crate::support::{Rest, Window, run_command};

const EIGHTY_MM: f64 = 80.0 / 25.4;

/// A cell of the shape `id` of the first page as a number; 0 where nothing holds it.
fn held(w: &Window, id: u32, cell: &CellAddr) -> f64 {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let res = Resolver::new(doc);
    let found = res.resolve(&SheetRef::Shape(at), cell);
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)).unwrap_or(0.0)
}

/// The names of the layers of the first page that hold a shape: the page holds the connector alone.
fn layers(w: &mut Window) -> Vec<String> {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let listed = w.state_mut().execute("layer.list", &json!({"page": page})).unwrap();
    listed["layers"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|layer| layer["shapes"].as_u64().is_some_and(|n| n > 0))
        .map(|layer| layer["name"].as_str().unwrap().to_owned())
        .collect()
}

/// Chooses the tool, drags 80 mm across and holds the connector made.
#[track_caller]
fn the_tool_makes_the_connector(mut w: Window, state: &str) {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    w.state_mut().execute("page.scale", &json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"})).unwrap();
    w.rest();
    run_command(&mut w, "snap.set", json!({"snap": false}));
    let before = shape_ids(&w);
    run_command(&mut w, "tool.connector", json!({}));
    assert_eq!(shape_ids(&w), before, "{state}: choosing the tool makes nothing");
    drag_with(&mut w, (2.0, 4.0), (2.0 + EIGHTY_MM, 4.0), Modifiers::NONE);
    let made: Vec<u32> = shape_ids(&w).into_iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(made.len(), 1, "{state}: one connector: {made:?}");
    let id = made[0];
    let direct = |name: &str| CellAddr::direct(name);
    let (dx, dy) = (held(&w, id, &direct("EndX")) - held(&w, id, &direct("BeginX")), held(&w, id, &direct("EndY")) - held(&w, id, &direct("BeginY")));
    assert!((dx - EIGHTY_MM).abs() < 0.02 && dy.abs() < 0.02, "{state}: the span {dx} {dy}");
    let size = held(&w, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")) * 72.0;
    assert!((size - 8.0).abs() < 0.01, "{state}: text of {size} pt");
    assert_eq!(held(&w, id, &direct("ShapeRouteStyle")), 0.0, "{state}: the page's route");
    // The line as it is drawn, whether a style or the page's theme gives it.
    let looks = w.state_mut().execute("shape.formatting", &json!({"ids": [id], "page": page})).unwrap();
    let look = &looks["shapes"][0];
    assert_eq!((look["pattern"].as_u64(), look["begin_arrow"].as_u64(), look["end_arrow"].as_u64()), (Some(1), Some(0), Some(4)), "{state}: {look}");
    assert_eq!(layers(&mut w), ["Connector"], "{state}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A US drawing with Basic Shapes open and no flowchart stencil.
fn basic_shapes_drawing() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "file.new", json!({"units": "us"}));
    run_command(&mut w, "stencil.open", json!({"id": "basic"}));
    w.rest();
    w
}

fn from_template(template: &str) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "file.new", json!({"template": template}));
    w.rest();
    w
}

#[test]
fn on_a_basic_flowchart_drawing_the_connector_tool_makes_the_dynamic_connector() {
    the_tool_makes_the_connector(from_template("basic_flowchart"), "Basic Flowchart");
}

#[test]
fn on_a_basic_diagram_drawing_with_basic_shapes_on_view_the_connector_tool_does_the_same() {
    let mut w = basic_shapes_drawing();
    click_title(&mut w, "Basic Shapes");
    the_tool_makes_the_connector(w, "Basic Diagram, Basic Shapes on view");
}

#[test]
fn with_the_flowchart_stencil_opened_and_on_view_the_connector_tool_does_the_same() {
    let mut w = basic_shapes_drawing();
    run_command(&mut w, "stencil.open", json!({"id": "flowchart"}));
    click_title(&mut w, "Basic Flowchart");
    the_tool_makes_the_connector(w, "the flowchart stencil on view");
}

#[test]
fn with_basic_shapes_on_view_again_and_the_flowchart_stencil_still_open_the_connector_tool_does_the_same() {
    let mut w = basic_shapes_drawing();
    run_command(&mut w, "stencil.open", json!({"id": "flowchart"}));
    click_title(&mut w, "Basic Flowchart");
    click_title(&mut w, "Basic Shapes");
    the_tool_makes_the_connector(w, "Basic Shapes on view again");
}
