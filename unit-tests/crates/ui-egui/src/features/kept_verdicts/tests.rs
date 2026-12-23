use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{DiacraftApp, work};

/// What the ribbon is told: whether Remove Theme can be used, whether Allow Themes reads as ticked and whether Edit Data Graphic can be used.
fn answers(app: &DiacraftApp) -> [bool; 3] {
    [app.remove_theme_verdict().is_ok(), app.themes_allowed(), app.data_graphic_edit_verdict("data_graphic.edit").is_ok()]
}

fn run(app: &mut DiacraftApp, id: &str, params: Value) -> Value {
    app.execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn drop_box(app: &mut DiacraftApp, x: f64) -> u32 {
    let made = run(app, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// A drawing with two boxes of one theme, the first with a data graphic, and the first selected.
fn themed() -> (DiacraftApp, u32, u32) {
    let mut app = DiacraftApp::new(Session::new(), None);
    run(&mut app, "file.new", json!({}));
    let first = drop_box(&mut app, 3.0);
    let second = drop_box(&mut app, 7.0);
    run(&mut app, "theme.apply", json!({"theme": "tidepool"}));
    run(&mut app, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    run(&mut app, "data_graphic.apply", json!({"graphic": "Plan", "ids": [first]}));
    app.select(&[first]);
    assert_eq!(app.selection(), [first]);
    (app, first, second)
}

/// The answers, and how many of them were read from the drawing rather than kept.
fn asked(app: &DiacraftApp) -> ([bool; 3], usize) {
    work::reset();
    let got = answers(app);
    (got, work::work().verdicts_read)
}

/// Two boxes joined by a connector, the connector selected.
fn routed() -> (DiacraftApp, u32, u32) {
    let mut app = DiacraftApp::new(Session::new(), None);
    run(&mut app, "file.new", json!({}));
    let first = drop_box(&mut app, 3.0);
    let connector = join(&mut app, first);
    app.select(&[connector]);
    assert_eq!(app.selection(), [connector]);
    (app, first, connector)
}

/// Drops a second box and joins `from` to it by a connector, which is returned.
fn join(app: &mut DiacraftApp, from: u32) -> u32 {
    let to = drop_box(app, 7.0);
    let made = run(app, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// The reroute setting of the connectors selected, and how many answers were read from the drawing rather than kept.
fn rerouted(app: &DiacraftApp) -> (Option<&'static str>, usize) {
    work::reset();
    let got = app.selected_reroute();
    (got, work::work().verdicts_read)
}

fn add_page(app: &mut DiacraftApp) -> u32 {
    let made = run(app, "page.add", json!({}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// Puts `other`'s drawing in the place of `app`'s, as opening a file does, once moves of its shape `id` have brought it to the same revision.
fn open_in_place(app: &mut DiacraftApp, mut other: DiacraftApp, id: u32) {
    let revision = app.session().revision();
    while other.session().revision() < revision {
        run(&mut other, "shape.move", json!({"ids": [id], "dx": 0.1, "dy": 0.0, "page": 1}));
    }
    assert_eq!(other.session().revision(), revision);
    app.session = std::mem::replace(&mut other.session, Session::new());
    app.drawing_replaced();
}

#[test]
fn a_verdict_is_read_once_while_the_drawing_the_page_and_the_selection_stay() {
    let (app, ..) = themed();
    assert_eq!(asked(&app), ([true, true, true], 3));
    for _ in 0..3 {
        assert_eq!(asked(&app), ([true, true, true], 0));
    }
}

#[test]
fn a_verdict_is_read_again_after_an_edit_and_after_its_undo() {
    let (mut app, first, _) = themed();
    asked(&app);
    run(&mut app, "shape.allow_themes", json!({"ids": [first], "allow": false, "page": 1}));
    assert_eq!(asked(&app), ([false, false, true], 3));
    run(&mut app, "edit.undo", json!({}));
    app.select(&[first]);
    assert_eq!(asked(&app), ([true, true, true], 3));
    run(&mut app, "data_graphic.remove", json!({"ids": [first]}));
    assert_eq!(asked(&app), ([true, true, false], 3));
    run(&mut app, "edit.undo", json!({}));
    app.select(&[first]);
    assert_eq!(asked(&app), ([true, true, true], 3));
}

#[test]
fn a_verdict_is_read_again_for_another_selection() {
    let (mut app, first, second) = themed();
    asked(&app);
    app.select(&[second]);
    assert_eq!(asked(&app), ([true, true, false], 3), "the second box has no data graphic");
    app.select(&[first]);
    assert_eq!(asked(&app).0, [true, true, true]);
}

#[test]
fn a_verdict_is_read_again_when_only_the_page_on_view_changes() {
    let (mut app, first, _) = themed();
    let other = add_page(&mut app);
    run(&mut app, "page.select", json!({"id": 1}));
    app.select(&[first]);
    assert_eq!(asked(&app).0, [true, true, true]);
    let revision = app.session().revision();
    run(&mut app, "page.select", json!({"id": other}));
    assert_eq!((app.session().revision(), app.selection()), (revision, [first].as_slice()), "no edit, and the selection stays");
    let (got, read) = asked(&app);
    assert!(!got[2], "Edit Data Graphic works on the shapes selected on the page on view");
    assert_eq!(
        read, 2,
        "both answers about the theme are read again, and the data graphic needs no reading while the selection is off the page on view"
    );
}

#[test]
fn a_verdict_is_read_again_for_another_drawing_at_the_same_revision() {
    let (mut app, first, _) = themed();
    assert_eq!(asked(&app).0, [true, true, true]);
    let mut other = DiacraftApp::new(Session::new(), None);
    run(&mut other, "file.new", json!({}));
    let plain = drop_box(&mut other, 3.0);
    assert_eq!(plain, first, "the box of the other drawing has the number of the themed one");
    open_in_place(&mut app, other, plain);
    app.select(&[plain]);
    assert_eq!(asked(&app), ([false, true, false], 3));
}

#[test]
fn the_reroute_setting_is_read_once_and_again_after_an_edit_and_its_undo() {
    let (mut app, _, connector) = routed();
    assert_eq!(rerouted(&app), (Some("freely"), 1));
    assert_eq!(rerouted(&app), (Some("freely"), 0));
    run(&mut app, "connector.reroute", json!({"ids": [connector], "mode": "never"}));
    assert_eq!(rerouted(&app), (Some("never"), 1));
    run(&mut app, "edit.undo", json!({}));
    app.select(&[connector]);
    assert_eq!(rerouted(&app), (Some("freely"), 1));
}

#[test]
fn the_reroute_setting_is_read_again_for_another_selection() {
    let (mut app, first, connector) = routed();
    rerouted(&app);
    app.select(&[first]);
    assert_eq!(rerouted(&app), (None, 1), "a box is no connector");
    app.select(&[connector]);
    assert_eq!(rerouted(&app), (Some("freely"), 1));
}

#[test]
fn the_reroute_setting_is_read_again_when_only_the_page_on_view_changes() {
    let (mut app, _, connector) = routed();
    let other = add_page(&mut app);
    run(&mut app, "page.select", json!({"id": 1}));
    app.select(&[connector]);
    rerouted(&app);
    let revision = app.session().revision();
    run(&mut app, "page.select", json!({"id": other}));
    assert_eq!((app.session().revision(), app.selection()), (revision, [connector].as_slice()), "no edit, and the selection stays");
    assert_eq!(rerouted(&app), (Some("freely"), 1));
}

#[test]
fn the_reroute_setting_is_read_again_for_another_drawing_at_the_same_revision() {
    let (mut app, _, connector) = routed();
    run(&mut app, "connector.reroute", json!({"ids": [connector], "mode": "never"}));
    assert_eq!(rerouted(&app).0, Some("never"));
    let (other, first, its_connector) = routed();
    assert_eq!(its_connector, connector, "the connector of the other drawing has the number of this one");
    open_in_place(&mut app, other, first);
    app.select(&[connector]);
    assert_eq!(rerouted(&app), (Some("freely"), 1));
}
