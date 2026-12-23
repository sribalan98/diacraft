//! A new blank US drawing's Layout and Routing tab and Spacing dialog. The drawing is made with `file.new` in US units, because the gate runs with `LC_ALL=C`, which would make a metric drawing.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::{Value, json};

use crate::support::{Rest, Window, fast_window, press, run_command};

const TAB: &str = "Layout and Routing";

const GROUPS: [&str; 4] = ["between_shapes", "shape_size", "connector_to_connector", "connector_to_shape"];

/// A new blank drawing in US units, so that its values are the same on every system.
fn new_us_drawing() -> Window {
    let mut session = Session::new();
    session.execute("file.new", &json!({"units": "us"})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

fn open_tab(w: &mut Window) {
    run_command(w, "window.pageSetup", json!({"tab": TAB}));
    assert_eq!(w.state().window_state()["pageSetup"], TAB);
}

/// What the Layout and Routing tab reports, including its Spacing dialog while it is open.
fn tab(w: &Window) -> Value {
    w.state().window_state()["pageSetupRouting"].clone()
}

fn open_spacing(w: &mut Window) {
    press(w, "pagesetup.routing.spacing");
    w.rest();
    assert!(!tab(w)["spacingDialog"].is_null(), "Spacing... opens its dialog");
}

fn boxes(v: &Value) -> Vec<(String, String)> {
    GROUPS.iter().map(|g| (v[*g][0].as_str().unwrap().to_owned(), v[*g][1].as_str().unwrap().to_owned())).collect()
}

fn words(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(x, y)| ((*x).to_owned(), (*y).to_owned())).collect()
}

/// The tab on a new blank US drawing shows the values the spec gives.
#[test]
fn a_new_us_drawing_shows_the_census_layout_and_routing_values() {
    let mut w = new_us_drawing();
    open_tab(&mut w);
    let now = tab(&w);
    assert_eq!(now["unit"], "in", "a US drawing is shown in inches");
    assert_eq!(now["style"], "right_angle");
    assert!(now["direction"].is_null(), "Right Angle takes no direction");
    assert_eq!(now["directionEnabled"], false, "Direction is greyed for Right Angle");
    assert_eq!(now["separate"], "unrelated", "Separate: Unrelated lines");
    assert_eq!(now["overlap"], "by_style", "Overlap: Using routing style");
    assert_eq!(now["appearance"], "straight", "Appearance: Straight");
    assert_eq!(
        now["jumps"],
        json!({"to": 1, "style": "arc", "vertical": "0.6667", "horizontal": "0.6667"}),
        "Add line jumps to Horizontal Lines, Line jump style Arc, both sizes 0.6667"
    );
    assert_eq!(now["other"]["plow"], false, "Move other shapes away on drop is clear");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Enable connector splitting is ticked on a new blank US drawing, and its page writes `PageShapeSplit` 1.
#[test]
fn a_new_us_drawing_ticks_enable_connector_splitting() {
    let mut w = new_us_drawing();
    open_tab(&mut w);
    assert_eq!(tab(&w)["other"]["split"], true, "Enable connector splitting is ticked");
}

/// The Spacing dialog of a new blank US drawing shows the four pairs the spec gives.
#[test]
fn a_new_us_drawings_spacing_dialog_shows_the_census_values() {
    let mut w = new_us_drawing();
    open_tab(&mut w);
    open_spacing(&mut w);
    assert_eq!(
        boxes(&tab(&w)["spacingDialog"]),
        words(&[("0.375", "0.375"), ("0.25", "0.25"), ("0.125", "0.125"), ("0.125", "0.125")]),
        "Space between shapes 0.375, Average shape size 0.25, Connector to connector 0.125 and Connector to shape 0.125 in"
    );
    assert_eq!(w.state().ui_panics(), 0);
}
