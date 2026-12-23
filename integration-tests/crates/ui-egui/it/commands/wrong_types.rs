//! A window command refuses a parameter of the wrong type in words and leaves the drawing as it was. A null optional parameter is left out.

use serde_json::json;

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, run_command};

fn drop_at(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    let answer = w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

fn rect_window() -> (Window, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    let rect = drop_at(&mut w, "rectangle", 3.0, 4.0);
    select(&mut w, &[rect]);
    (w, rect)
}

fn fixture() -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    let rect = drop_at(&mut w, "rectangle", 3.0, 4.0);
    drop_at(&mut w, "orgchart.manager", 7.0, 8.0);
    w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2})).unwrap();
    select(&mut w, &[rect]);
    w.rest();
    w
}

fn gradient_fixture() -> Window {
    let (mut w, _rect) = rect_window();
    run_command(&mut w, "format.gradient", json!({"kind": "linear"}));
    w
}

fn container_fixture() -> Window {
    let (mut w, _rect) = rect_window();
    let made = w.state_mut().execute("container.add", &json!({"x": 10.0, "y": 2.0, "width": 2.0, "height": 1.0})).unwrap();
    let container = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    select(&mut w, &[container]);
    w.rest();
    w
}

#[test]
fn a_parameter_of_the_wrong_type_is_refused_in_words_and_changes_nothing() {
    let mut w = fixture();
    let cases = [
        ("window.orgChartDo", json!({"op": 7}), "`op` must be text"),
        ("window.orgChartDo", json!({"op": "relayout", "value": 7}), "`value` must be text"),
        ("window.orgChartDo", json!({"op": "relayout", "path": 7}), "`path` must be text"),
        ("window.containerAdd", json!({"style": 7}), "`style` must be text"),
        ("window.containerDo", json!({"op": 7}), "`op` must be text"),
        ("window.containerDo", json!({"op": "style", "value": 7}), "`value` must be text"),
        ("window.swimlaneDo", json!({"op": 7}), "`op` must be text"),
        ("window.swimlaneDo", json!({"op": "rotate_label", "value": 7}), "`value` must be text"),
        ("format.gradient", json!({"remove_stop": "yes"}), "`remove_stop` must be true or false"),
        ("format.gradient", json!({"add_stop": "yes"}), "`add_stop` must be true or false"),
        ("format.gradient", json!({"target": 7, "add_stop": true}), "`target` must be text"),
        ("format.gradient", json!({"add_stop": true, "stop": "first"}), "`stop` must be a whole number"),
        ("format.gradient", json!({"stop_color": 7}), "`stop_color` must be text"),
        ("format.gradient", json!({"stop_position": "middle"}), "`stop_position` must be a number from 0 to 1"),
        ("format.gradient", json!({"stop_transparency": "half"}), "`stop_transparency` must be a number from 0 to 100"),
        ("arrange.convert_to_group", json!({"break_master": "yes"}), "`break_master` must be true or false"),
        ("window.newComment", json!({"id": "one"}), "`id` must be a whole number"),
        ("window.newComment", json!({"page": "one"}), "`page` must be a whole number"),
        ("window.showComment", json!({"comment": "one"}), "`comment` must be a whole number"),
        ("window.recentNumber", json!({"count": "three"}), "`count` must be a whole number from 0 to 50"),
        ("window.recoveryInterval", json!({"minutes": "ten"}), "minutes must be a whole number from 0 to 120"),
        ("window.shapeReports", json!({"report": 7}), "`report` must be text"),
        ("window.connectionMinGap", json!({"inches": "wide"}), "`inches` must be a number of paper inches"),
        ("window.compareDrawings", json!({"choose": "one"}), "`choose` must be a whole number"),
    ];
    let mut wrong = Vec::new();
    for (command, params, needle) in cases {
        let before = w.state().session().revision();
        match w.state_mut().execute(command, &params) {
            Ok(_) => wrong.push(format!("{command} {params}: accepted")),
            Err(error) if !error.to_string().contains(needle) => wrong.push(format!("{command} {params}: {error}")),
            Err(_) => {}
        }
        if w.state().session().revision() != before {
            wrong.push(format!("{command} {params}: the drawing changed"));
        }
    }
    assert!(wrong.is_empty(), "a wrong type was not refused in words:\n{}", wrong.join("\n"));
}

#[test]
fn a_null_optional_parameter_is_left_out() {
    let cases = [
        ("window.orgChartDo", json!({"op": "relayout", "value": null, "path": null})),
        ("window.containerAdd", json!({"style": null})),
        ("window.containerDo", json!({"op": "lock", "value": null})),
        ("window.swimlaneDo", json!({"op": "rotate_label", "value": null})),
        (
            "format.gradient",
            json!({"stop_color": "#ff0000", "stop": null, "target": null, "stop_position": null, "stop_transparency": null, "add_stop": null, "remove_stop": null}),
        ),
        ("arrange.convert_to_group", json!({"break_master": null})),
        ("window.newComment", json!({"id": null, "page": null})),
        ("window.shapeReports", json!({"report": null, "close": null})),
        ("window.compareDrawings", json!({"choose": null})),
    ];
    for (command, params) in cases {
        let mut w = match command {
            "window.orgChartDo" | "window.swimlaneDo" => fixture(),
            "window.containerDo" => container_fixture(),
            "format.gradient" => gradient_fixture(),
            _ => rect_window().0,
        };
        let answer = w.state_mut().execute(command, &params);
        assert!(answer.is_ok(), "{command} with null optional parameters: {:?}", answer.err());
    }
}
