//! A shape on a locked layer is not edited by a call that reaches it through something else: its data set, its Shape Data set, its list or the dimension tied to it
//! (`docs/commands/page.md`; `docs/commands/data.md`: "A shape on a locked layer is neither linked nor unlinked").

use std::sync::Arc;

use diacraft_doc::{Owner, Shape};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::{blank_session, check_session, run};

/// The shape `id` of page 1, whole.
fn shape(s: &Session, id: u32) -> Arc<Shape> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    doc.shape(&at).unwrap().clone()
}

/// Puts the shape `id` on a layer of its own and locks the layer.
fn hold(s: &mut Session, id: u32) {
    run(s, "layer.add", json!({"name": "Held"}));
    run(s, "layer.assign", json!({"ids": [id], "layers": ["Held"]}));
    run(s, "layer.set", json!({"layer": "Held", "lock": true}));
    let refused = s.execute("shape.move", &json!({"ids": [id], "dx": 1, "dy": 0})).unwrap_err().to_string();
    assert!(refused.contains("locked"), "the layer holds the shape: {refused}");
}

/// Runs a call that does not name the shape `id`, which is on the locked layer, and asserts that it is refused in words that name the shape and its layer, and that the shape is
/// there and as it was.
fn refused(s: &mut Session, id: u32, command: &str, params: &Json) {
    let before = shape(s, id);
    let why = s.execute(command, params).expect_err("a call that would write a shape on a locked layer is refused").to_string();
    check_session(s).unwrap();
    assert!(why.contains(&format!("shape {id} is on layer")) && why.contains("\"Held\""), "{command} {params}: {why}");
    assert!(shape(s, id) == before, "{command} {params} changed shape {id}, which is on a locked layer: {why}");
}

/// A page with the shape 1 linked to the first row of the data set 1, whose columns are Name and Cost.
fn linked() -> Session {
    let mut s = blank_session();
    // "Name,Cost\nA,1\nB,2\n"
    run(&mut s, "data.import", json!({"kind": "csv", "path": "t.csv", "bytes": "TmFtZSxDb3N0CkEsMQpCLDIK"}));
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
    run(&mut s, "data.link", json!({"set": 1, "row": 1, "shapes": [1]}));
    s
}

/// A page with the shape 1, which has the fields of the Shape Data set "S".
fn with_a_set() -> Session {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
    run(&mut s, "shapedata.set_add", json!({"name": "S"}));
    run(&mut s, "shapedata.set_define", json!({"name": "S", "fields": [{"label": "Cost", "type": "number", "value": "3"}]}));
    run(&mut s, "shapedata.set_apply", json!({"sets": ["S"], "ids": [1]}));
    s
}

/// The list of lanes 2 is on a locked layer and its lanes are not: its order is a cell of the list.
#[test]
fn a_list_of_lanes_on_a_locked_layer_keeps_its_order() {
    let mut s = blank_session();
    run(&mut s, "swimlane.create", json!({"x": 1, "y": 8, "lanes": 3}));
    hold(&mut s, 2);
    refused(&mut s, 2, "list.reorder", &json!({"list": 2, "ids": [5], "at": 1}));
}

#[test]
fn removing_a_data_set_does_not_unlink_a_shape_on_a_locked_layer() {
    let mut s = linked();
    hold(&mut s, 1);
    refused(&mut s, 1, "data.set", &json!({"set": 1, "remove": true}));
}

#[test]
fn a_column_renamed_hidden_or_retyped_leaves_a_shape_on_a_locked_layer_alone() {
    for change in [json!({"display_name": "Price"}), json!({"visible": false}), json!({"type": "string"})] {
        let mut s = linked();
        hold(&mut s, 1);
        let mut params = json!({"set": 1, "column": "Cost"});
        params.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        refused(&mut s, 1, "data.columns", &params);
    }
}

#[test]
fn a_shape_data_set_defined_again_renamed_or_deleted_leaves_a_shape_on_a_locked_layer_alone() {
    for (command, params) in [
        ("shapedata.set_define", json!({"name": "S", "fields": [{"label": "Owner", "type": "string", "value": "x"}]})),
        ("shapedata.set_delete", json!({"name": "S"})),
        ("shapedata.set_rename", json!({"name": "S", "to": "T"})),
    ] {
        let mut s = with_a_set();
        hold(&mut s, 1);
        refused(&mut s, 1, command, &params);
    }
}

/// The wall 1 is on a locked layer and the dimension 2, which is tied to it, is not: a length typed into the dimension is the wall's.
#[test]
fn a_length_typed_into_a_dimension_does_not_resize_a_wall_on_a_locked_layer() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "walls-shell-structure.wall", "page": 1, "x": 4, "y": 4}));
    run(&mut s, "shape.run_action", json!({"id": 1, "row": "AddaDimension"}));
    hold(&mut s, 1);
    refused(&mut s, 1, "shape.set_text", &json!({"id": 2, "text": "5 in"}));
}

/// The last part of a Gantt chart, a cell of its last task, is on a locked layer: a chart built again takes its parts away and makes them again.
#[test]
fn a_gantt_chart_built_again_leaves_a_part_on_a_locked_layer_alone() {
    for (command, params) in [
        ("gantt.chart", json!({"id": 1, "tasks": 4})),
        ("gantt.task", json!({"ids": [1], "action": "new"})),
        ("gantt.task", json!({"ids": [1], "action": "scroll_right"})),
    ] {
        let mut s = blank_session();
        run(&mut s, "shape.drop", json!({"master": "gantt.gantt-chart-frame", "page": 1, "x": 5, "y": 5}));
        run(&mut s, "gantt.chart", json!({"id": 1, "tasks": 3, "start": "2027-03-01", "finish": "2027-03-12"}));
        let last = s.document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).max().unwrap();
        hold(&mut s, last);
        refused(&mut s, last, command, &params);
    }
}

/// The milestone is on a locked layer and the timeline 1 it stands on is not: new dates of the timeline move it along the line.
#[test]
fn a_timeline_with_new_dates_does_not_move_a_milestone_on_a_locked_layer() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "timeline.block-timeline", "page": 1, "x": 5, "y": 5}));
    run(&mut s, "timeline.configure", json!({"id": 1, "start": "2027-01-01", "finish": "2027-07-01"}));
    let milestone = run(&mut s, "shape.drop", json!({"master": "timeline.pin-milestone", "page": 1, "x": 5, "y": 5}))["id"].as_u64().unwrap();
    let milestone = u32::try_from(milestone).unwrap();
    hold(&mut s, milestone);
    refused(&mut s, milestone, "timeline.configure", &json!({"id": 1, "start": "2026-10-01", "finish": "2027-12-01"}));
}

/// The shape 1 has the data graphic "G" and is on a locked layer: a change of the data graphic draws it again. (`data_graphic.delete` refuses such a shape.)
#[test]
fn a_data_graphic_changed_does_not_draw_a_shape_on_a_locked_layer_again() {
    let text = |field: &str| json!({"type": "text", "field": field});
    for (command, params) in [
        ("data_graphic.define", json!({"name": "G", "items": [text("{Owner}")]})),
        ("data_graphic.item", json!({"name": "G", "item": {"type": "data_bar", "field": "{Cost}"}})),
        ("data_graphic.edit", json!({"name": "G", "show_border": true})),
        ("data_graphic.item_delete", json!({"name": "G", "index": 1})),
    ] {
        let mut s = blank_session();
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
        run(&mut s, "shapedata.define", json!({"id": 1, "fields": [{"label": "Cost", "type": "number", "value": "3"}]}));
        run(&mut s, "data_graphic.define", json!({"name": "G", "items": [text("{Cost}")]}));
        run(&mut s, "data_graphic.apply", json!({"graphic": "G", "ids": [1]}));
        hold(&mut s, 1);
        refused(&mut s, 1, command, &params);
    }
}

/// A part of a flowchart's structure, its list of lanes, a lane or a phase, is on a locked layer and the call does not name it: a layout that would move or resize it is refused
/// (`docs/commands/containers.md`, "In the window"), as `swimlane.insert` and `swimlane.resize` are.
#[test]
fn a_swimlane_command_leaves_the_parts_on_a_locked_layer_alone() {
    // 1 is the frame, 2 the list of lanes, 3 and 4 the lanes, 5 the list of phases, 6 and 7 the phases.
    for (held, command, params) in [
        (4, "swimlane.orientation", json!({"orientation": "vertical"})),
        (7, "swimlane.insert_phase", json!({})),
        (3, "swimlane.rotate_label", json!({"ids": [1]})),
        (2, "swimlane.move", json!({"lane": 4, "to": 0})),
    ] {
        let mut s = blank_session();
        run(&mut s, "swimlane.create", json!({"x": 1, "y": 8, "lanes": 2, "phases": 2}));
        hold(&mut s, held);
        refused(&mut s, held, command, &params);
    }
}

/// The last part of a calendar, a cell of a day, is on a locked layer: another month takes the parts away and makes them again.
#[test]
fn a_calendar_of_another_month_leaves_a_part_on_a_locked_layer_alone() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "calendar.month", "page": 1, "x": 5, "y": 5}));
    let last = s
        .document()
        .unwrap()
        .page(1)
        .unwrap()
        .shapes
        .iter()
        .flat_map(|shape| shape.children.iter().map(|part| part.id))
        .max()
        .expect("a calendar has parts");
    hold(&mut s, last);
    refused(&mut s, last, "calendar.configure", &json!({"id": 1, "month": 2, "year": 2028}));
}

/// A design data graphic is on the layer of data graphics. Locked, the layer keeps the graphic: no call takes it away with its shape, as `edit.cut` does not.
#[test]
fn a_data_graphic_on_a_locked_layer_is_not_taken_away_with_its_shape() {
    for (command, params) in [
        ("edit.cut", json!({"ids": [1]})),
        ("shape.delete", json!({"ids": [1]})),
        ("data_graphic.remove", json!({"ids": [1]})),
        ("data_graphic.apply", json!({"design": "sail-tag", "field": "Progress", "ids": [1]})),
    ] {
        let mut s = blank_session();
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
        run(&mut s, "shapedata.define", json!({"id": 1, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}));
        let applied = run(&mut s, "data_graphic.apply", json!({"design": "reef-beads", "ids": [1]}));
        let graphic = u32::try_from(applied["graphics"][0]["graphic"].as_u64().unwrap()).unwrap();
        run(&mut s, "layer.set", json!({"layer": 0, "lock": true}));
        let before = shape(&s, graphic);
        let why = s.execute(command, &params).expect_err(&format!("{command} is refused")).to_string();
        check_session(&s).unwrap();
        assert!(why.contains("locked") && why.contains("\"Data Graphic\""), "{command}: {why}");
        assert!(shape(&s, graphic) == before, "{command} changed the graphic, which is on a locked layer: {why}");
    }
}

/// A person has put a part of a data graphic on a locked layer of its own, in place of the layer of data graphics or beside it, that one locked too: the graphic is not taken off its
/// shape or drawn again, which would take the part or write it.
#[test]
fn a_data_graphic_with_a_part_on_a_locked_layer_is_not_taken_off_or_drawn_again() {
    let text = json!({"type": "text", "field": "{Cost}"});
    let calls = [
        ("data_graphic.remove", json!({"ids": [1]})),
        ("data_graphic.define", json!({"name": "G", "items": [text.clone(), {"type": "data_bar", "field": "{Cost}"}]})),
    ];
    for (beside, (command, params)) in [false, true].into_iter().flat_map(|beside| calls.iter().map(move |call| (beside, call))) {
        let mut s = blank_session();
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3, "y": 3}));
        run(&mut s, "shapedata.define", json!({"id": 1, "fields": [{"label": "Cost", "type": "number", "value": "3"}]}));
        run(&mut s, "data_graphic.define", json!({"name": "G", "items": [text.clone()]}));
        run(&mut s, "data_graphic.apply", json!({"graphic": "G", "ids": [1]}));
        let part = shape(&s, 1).children.iter().next().expect("the graphic has a part").id;
        if beside {
            run(&mut s, "layer.add", json!({"name": "Held"}));
            run(&mut s, "layer.assign", json!({"ids": [part], "layers": ["Held"], "mode": "add"}));
            run(&mut s, "layer.set", json!({"layer": "Data Graphic", "lock": true}));
            run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
        } else {
            hold(&mut s, part);
        }
        refused(&mut s, part, command, params);
    }
}
