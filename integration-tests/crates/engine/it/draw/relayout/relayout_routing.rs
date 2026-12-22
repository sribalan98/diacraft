//! Where a layout writes the routing style. With the box ticked the whole page takes it and the connectors follow the page, those with a
//! style of their own keeping it; with the box cleared nothing of it is written.

use diacraft_engine::Session;
use diacraft_engine::draw::{PathStyle, connector_style};
use serde_json::{Value, json};

use crate::draw::relayout::relayout::{join, page_cell, us_page};
use crate::draw::route::route_around::number_or_zero;
use crate::draw::route::route_settings::put_page;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{run, snapshot};

/// The two cells a connector holds of its own when the style is its own.
const OWN: [&str; 2] = ["ShapeRouteStyle", "ConLineRouteExt"];

/// The three Process shapes A, B and C in a column, joined A to B, B to C and A to C, on a page whose `RouteStyle` is 6 and `LineRouteExt` 0. → the session, the shapes and the three
/// connectors in that order.
fn three() -> (Session, Vec<u32>, Vec<u32>) {
    let mut s = us_page(0.5);
    let shapes: Vec<u32> = [8.5, 6.0, 3.5].iter().map(|&y| drop_shape(&mut s, "process", 5.5, y)).collect();
    let wires: Vec<u32> = [(0, 1), (1, 2), (0, 2)].iter().map(|&(a, b)| join(&mut s, shapes[a], shapes[b])).collect();
    put_page(&mut s, "RouteStyle", "6");
    put_page(&mut s, "LineRouteExt", "0");
    (s, shapes, wires)
}

/// Re-Layout Page as V12 asks it: Flowchart, Top to Bottom, Spacing 0.5 in, and `more`.
fn lay_out(s: &mut Session, more: Value) {
    let mut params = json!({"style": "flowchart", "direction": "top_to_bottom", "spacing": 0.5});
    if let (Some(map), Some(more)) = (params.as_object_mut(), more.as_object()) {
        map.extend(more.clone());
    }
    run(s, "page.relayout", params);
}

fn right_angle(appearance: &str, apply: bool) -> Value {
    json!({"connector_style": "right_angle", "appearance": appearance, "apply_routing": apply})
}

/// The two cells of each connector, as they resolve.
fn own(s: &Session, wires: &[u32]) -> Vec<[f64; 2]> {
    wires.iter().map(|&w| OWN.map(|name| number_or_zero(doc(s), w, name))).collect()
}

fn page_route(s: &Session) -> (Option<f64>, Option<f64>) {
    (page_cell(doc(s), "RouteStyle"), page_cell(doc(s), "LineRouteExt"))
}

/// Lays out, checks that it is one step named Lay Out Shapes, and that one Undo gives back the drawing before, every cell of it.
fn one_step(s: &mut Session, more: Value, check: impl FnOnce(&Session)) {
    let before = snapshot(s);
    lay_out(s, more);
    assert_eq!(snapshot(s).undo_steps, before.undo_steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Lay Out Shapes"));
    check(s);
    run(s, "edit.undo", json!({}));
    assert_eq!(snapshot(s).document, before.document, "one Undo gives back every cell");
}

#[test]
fn the_box_ticked_on_a_page_writes_the_page_cells_and_no_connector_cell() {
    let (mut s, _, wires) = three();
    one_step(&mut s, right_angle("straight", true), |s| {
        assert_eq!(page_route(s), (Some(1.0), Some(0.0)), "the page takes Right Angle, and LineRouteExt stays as it was");
        assert_eq!(own(s, &wires), vec![[0.0, 0.0]; 3], "no connector holds a style of its own");
        for &w in &wires {
            let facts = connector_style(doc(s), 1, w).unwrap();
            assert_eq!(facts.draws, PathStyle::RightAngle, "{w}");
        }
    });
}

#[test]
fn the_box_cleared_writes_neither_the_page_cells_nor_any_connector_cell() {
    let (mut s, _, wires) = three();
    let was = own(&s, &wires);
    one_step(&mut s, right_angle("straight", false), |s| {
        assert_eq!(page_route(s), (Some(6.0), Some(0.0)), "the page keeps its own style");
        assert_eq!(own(s, &wires), was, "the connectors as before");
    });
}

#[test]
fn curved_with_the_box_ticked_writes_line_route_ext_2_and_every_connector_is_drawn_curved() {
    let (mut s, _, wires) = three();
    one_step(&mut s, right_angle("curved", true), |s| {
        assert_eq!(page_route(s), (Some(1.0), Some(2.0)));
        assert_eq!(own(s, &wires), vec![[0.0, 0.0]; 3]);
        for &w in &wires {
            assert_eq!(connector_style(doc(s), 1, w).unwrap().draws, PathStyle::Curved, "{w}");
        }
    });
}

/// The connector from A to C set to Straight Lines (`ShapeRouteStyle` 16) with its own appearance Straight (`ConLineRouteExt` 1), as a Design tab choice leaves it.
fn with_straight_lines_of_its_own(s: &mut Session, wire: u32) {
    run(s, "connector.style", json!({"style": "straight", "ids": [wire]}));
    run(s, "sheet.set_cell", json!({"page": 1, "id": wire, "cell": "ShapeRouteStyle", "formula": "16"}));
    assert_eq!(own(s, &[wire]), vec![[16.0, 1.0]], "the connector holds a style of its own");
}

#[test]
fn a_connectors_own_straight_lines_and_appearance_survive_the_layout_with_the_box_ticked_or_cleared() {
    for apply in [true, false] {
        for appearance in ["straight", "curved"] {
            let (mut s, _, wires) = three();
            with_straight_lines_of_its_own(&mut s, wires[2]);
            one_step(&mut s, right_angle(appearance, apply), |s| {
                assert_eq!(own(s, &wires), vec![[0.0, 0.0], [0.0, 0.0], [16.0, 1.0]], "box {apply}, {appearance}: the connector keeps its own cells");
                assert_eq!(
                    connector_style(doc(s), 1, wires[2]).unwrap().draws,
                    PathStyle::CentreToCentre,
                    "box {apply}, {appearance}: still drawn straight"
                );
                let page = if apply { (Some(1.0), Some(if appearance == "curved" { 2.0 } else { 0.0 })) } else { (Some(6.0), Some(0.0)) };
                assert_eq!(page_route(s), page, "box {apply}, {appearance}: the page's cells");
            });
        }
    }
}

#[test]
fn the_box_ticked_on_a_selection_writes_the_selected_connectors_and_leaves_the_page_cells() {
    let (mut s, shapes, wires) = three();
    with_straight_lines_of_its_own(&mut s, wires[2]);
    let params = json!({
        "connector_style": "straight",
        "appearance": "straight",
        "apply_routing": true,
        "ids": [shapes[0], shapes[1], wires[0]],
    });
    one_step(&mut s, params, |s| {
        assert_eq!(
            own(s, &wires),
            vec![[2.0, 1.0], [0.0, 0.0], [16.0, 1.0]],
            "the connector between the selected shapes takes the style and appearance; the others keep theirs"
        );
        assert_eq!(page_route(s), (Some(6.0), Some(0.0)), "the page's cells stay as they were");
    });
}

#[test]
fn a_selection_of_the_shapes_without_the_connector_named_still_styles_the_connector_between_them() {
    let (mut s, shapes, wires) = three();
    let params = json!({
        "connector_style": "straight",
        "appearance": "straight",
        "apply_routing": true,
        "ids": [shapes[0], shapes[1]],
    });
    one_step(&mut s, params, |s| {
        assert_eq!(
            own(s, &wires),
            vec![[2.0, 1.0], [0.0, 0.0], [0.0, 0.0]],
            "only the connector with both ends on the selected shapes takes the style"
        );
        assert_eq!(page_route(s), (Some(6.0), Some(0.0)), "the page's cells stay as they were");
    });
}

#[test]
fn a_selection_of_a_connector_alone_gives_it_the_cells() {
    let (mut s, _, wires) = three();
    one_step(
        &mut s,
        json!({
            "connector_style": "straight",
            "appearance": "straight",
            "apply_routing": true,
            "ids": [wires[2]],
        }),
        |s| {
            assert_eq!(own(s, &wires), vec![[0.0, 0.0], [0.0, 0.0], [2.0, 1.0]]);
            assert_eq!(page_route(s), (Some(6.0), Some(0.0)), "the page's cells stay as they were");
        },
    );
}

#[test]
fn straight_writes_line_route_ext_1_only_where_the_page_reads_another() {
    let (mut s, _, wires) = three();
    put_page(&mut s, "LineRouteExt", "2");
    lay_out(&mut s, json!({"connector_style": "straight", "appearance": "straight", "apply_routing": true}));
    assert_eq!(page_route(&s), (Some(2.0), Some(1.0)), "the page read Curved, so Straight is written");
    assert_eq!(own(&s, &wires), vec![[0.0, 0.0]; 3], "and no connector holds a cell of its own");
}
