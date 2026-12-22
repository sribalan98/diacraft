//! Synthetic input requests are checked as a whole: a malformed one is refused in words and queues nothing.

use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;

fn app() -> DiacraftApp {
    DiacraftApp::new(diacraft_engine::Session::new(), None)
}

fn run(app: &mut DiacraftApp, method: &str, params: Value) -> Result<Value, String> {
    let Value::Object(params) = params else { panic!("the test params must be an object") };
    let ctx = Context::default();
    app.method_input(&ctx, method, &params)
}

#[test]
fn text_longer_than_the_limit_is_refused_and_queues_nothing() {
    let mut app = app();
    let error = run(&mut app, "ui.text", json!({"text": "a".repeat(1001)})).unwrap_err();
    assert!(error.contains("1000"), "{error}");
    assert!(app.synthetic.is_empty(), "a refused request queued input");
    let fits = "a".repeat(1000);
    run(&mut app, "ui.text", json!({"text": fits})).unwrap();
    assert!(matches!(app.synthetic.as_slice(), [egui::Event::Text(text)] if text == &fits));
}

#[test]
fn an_unknown_button_word_is_refused_and_queues_nothing() {
    let mut app = app();
    let requests = [
        ("ui.click", json!({"x": 10.0, "y": 20.0, "button": "rigth"})),
        ("ui.drag", json!({"x": 10.0, "y": 20.0, "toX": 30.0, "toY": 40.0, "button": "rigth"})),
        ("ui.release", json!({"x": 10.0, "y": 20.0, "button": "rigth"})),
    ];
    for (method, params) in requests {
        let error = run(&mut app, method, params).unwrap_err();
        assert!(error.contains("rigth"), "{method}: {error}");
        assert!(app.synthetic.is_empty(), "{method} queued input");
    }
}

#[test]
fn release_with_only_one_coordinate_is_refused_and_queues_nothing() {
    let mut app = app();
    for params in [json!({"y": 20.0}), json!({"x": 10.0})] {
        let error = run(&mut app, "ui.release", params).unwrap_err();
        assert!(error.contains("`x`") && error.contains("`y`"), "{error}");
        assert!(app.synthetic.is_empty(), "a refused release queued input");
    }
}

#[test]
fn a_coordinate_outside_the_32_bit_range_is_refused_and_queues_nothing() {
    let mut app = app();
    for params in [json!({"x": 1e39, "y": 0.0}), json!({"x": 0.0, "y": -1e39})] {
        let error = run(&mut app, "ui.move", params).unwrap_err();
        assert!(error.contains("`x`") && error.contains("`y`"), "{error}");
        assert!(app.synthetic.is_empty(), "a refused move queued input");
    }
}

#[test]
fn a_drag_with_a_non_finite_end_or_point_is_refused_and_queues_nothing() {
    let mut app = app();
    let requests = [
        json!({"x": 1e39, "y": 0.0, "toX": -1e39, "toY": 0.0}),
        json!({"x": 0.0, "y": 0.0, "toX": 1e39, "toY": 0.0}),
        json!({"x": 3.4e38, "y": 0.0, "toX": -3.4e38, "toY": 0.0}),
    ];
    for params in requests {
        let error = run(&mut app, "ui.drag", params).unwrap_err();
        assert!(error.contains("finite"), "{error}");
        assert!(app.synthetic.is_empty(), "a refused drag queued input");
    }
}
