//! Link with several shapes selected. The pointer and the
//! keyboard are given to egui as a person's would be; what is checked is the drawing, the history, the dialog's state and the notice.
//!
//! The brief's provisional rule: with several shapes the dialog opens on one new row, whatever links they hold, and OK
//! **adds** the rows typed to every shape (`hyperlink.add`), each keeping the links it holds. One shape works as before (`hyperlink.set`, the shape's own list).
//! The window is the testkit's fixed landscape page, so its inches are the same on every system.

use serde_json::{Value as Json, json};

use egui_kittest::kittest::Queryable;

use crate::edit::text::editing::{edit_window, type_text};
use crate::support::{Rest, Window, press, run_command};

const WEB: &str = "https://example.org/start";

fn state(w: &Window) -> Json {
    w.state().window_state()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn links_of(w: &mut Window, id: u32) -> Vec<Json> {
    w.state_mut().execute("hyperlink.list", &json!({"id": id})).unwrap()["links"].as_array().unwrap().clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// A window with two rectangles, both selected, on the Insert tab. → the window and the shapes.
fn two_selected() -> (Window, u32, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    let mut drop = |x: f64| {
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0})).unwrap()["id"].as_u64().unwrap() as u32
    };
    let (a, b) = (drop(3.0), drop(7.0));
    w.state_mut().execute("edit.select", &json!({"ids": [a, b]})).unwrap();
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    (w, a, b)
}

/// Types `address` into the dialog's Address box and presses OK.
fn type_and_ok(w: &mut Window, address: &str) {
    press(w, "links.address");
    type_text(w, address);
    press(w, "links.ok");
    w.rest();
}

/// F379: two rectangles selected, Link, an address typed, OK: both shapes hold the link, in one undo step named "Insert Hyperlinks", and one Undo clears both.
#[test]
fn link_with_two_rectangles_selected_links_both_in_one_undo_step() {
    let (mut w, a, b) = two_selected();
    assert!(
        enabled(&w, "ribbon.Insert.HyperlinkInsert"),
        "Link is live with two shapes selected: {:?}",
        w.state().command_enabled("window.hyperlinks")
    );
    let steps = undo_steps(&w);
    press(&mut w, "ribbon.Insert.HyperlinkInsert");
    w.rest();
    let dialog = state(&w)["hyperlinks"].clone();
    assert!(dialog.is_object(), "the dialog is open");
    assert_eq!(dialog["ids"], json!([a, b]), "for both shapes: {dialog}");
    assert_eq!(dialog["adding"], true, "{dialog}");
    assert_eq!(dialog["rows"].as_array().unwrap().len(), 1, "one new row to type in: {dialog}");
    assert!(w.state().element("links.heading").is_some(), "the list says what it is for");
    type_and_ok(&mut w, WEB);
    assert!(state(&w)["hyperlinks"].is_null(), "OK closes it: {}", state(&w)["hyperlinks"]);
    for id in [a, b] {
        let links = links_of(&mut w, id);
        assert_eq!(links.len(), 1, "shape {id}: {links:?}");
        assert_eq!(links[0]["address"], WEB);
    }
    assert_eq!(undo_steps(&w), steps + 1, "both shapes, one step");
    assert_eq!(undo_label(&w).as_deref(), Some("Insert Hyperlinks"));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(links_of(&mut w, a).is_empty() && links_of(&mut w, b).is_empty(), "one Undo cleared both");
    assert_eq!(w.state().ui_panics(), 0);
}

/// One shape works as before: the dialog shows the shape's own links, and OK sets its list with one `hyperlink.set`, named "Insert Hyperlinks" as the dialog's OK.
#[test]
fn link_with_one_shape_selected_works_as_before() {
    let (mut w, a, b) = two_selected();
    w.state_mut().execute("hyperlink.set", &json!({"id": a, "links": [{"address": "https://old.example/"}]})).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    run_command(&mut w, "window.hyperlinks", json!({}));
    let dialog = state(&w)["hyperlinks"].clone();
    assert_eq!((dialog["ids"].clone(), dialog["adding"].clone()), (json!([a]), json!(false)), "{dialog}");
    assert_eq!(dialog["rows"][0]["address"], "https://old.example/", "the shape's own link is listed: {dialog}");
    press(&mut w, "links.address");
    type_text(&mut w, "x");
    press(&mut w, "links.ok");
    w.rest();
    let links = links_of(&mut w, a);
    assert_eq!(links.len(), 1, "the link was changed, not added: {links:?}");
    assert_eq!(links[0]["address"], "https://old.example/x");
    assert_eq!(undo_label(&w).as_deref(), Some("Insert Hyperlinks"));
    assert!(links_of(&mut w, b).is_empty());
}

/// A shape that already holds a link is opened with the others on one new row, and keeps its link and gains the new one after it.
#[test]
fn a_shape_that_holds_a_link_keeps_it_and_gains_the_new_one() {
    let (mut w, a, b) = two_selected();
    w.state_mut().execute("hyperlink.set", &json!({"id": a, "links": [{"address": "mailto:me@example.org", "description": "Mail"}]})).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    run_command(&mut w, "window.hyperlinks", json!({}));
    let rows = state(&w)["hyperlinks"]["rows"].as_array().unwrap().clone();
    assert_eq!(rows.len(), 1, "the shapes' links differ: the list starts empty, on one new row: {rows:?}");
    assert_eq!(rows[0]["address"], "");
    type_and_ok(&mut w, WEB);
    let links = links_of(&mut w, a);
    assert_eq!(
        links.iter().map(|l| l["address"].as_str().unwrap()).collect::<Vec<_>>(),
        ["mailto:me@example.org", WEB],
        "kept, and the new one after it"
    );
    assert_eq!(links[0]["description"], "Mail");
    assert_eq!(links_of(&mut w, b).len(), 1);
}

/// The shared draft's empty row is named by its place in the list, for two shapes one of which holds a link.
#[test]
fn an_empty_row_of_a_shared_draft_is_named_by_its_place() {
    let (mut w, a, b) = two_selected();
    w.state_mut().execute("hyperlink.set", &json!({"id": a, "links": [{"address": "mailto:me@example.org"}]})).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    run_command(&mut w, "window.hyperlinks", json!({}));
    w.get_by_label("Hyperlink1");
    press(&mut w, "links.new");
    w.get_by_label("Hyperlink2");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A shape put on a locked layer while the dialog is open is passed over at OK, and one notice says how many were: the other shape gains the link.
#[test]
fn a_shape_on_a_locked_layer_is_skipped_with_one_notice() {
    let (mut w, a, b) = two_selected();
    run_command(&mut w, "window.hyperlinks", json!({}));
    for (command, params) in [
        ("layer.add", json!({"name": "Frozen"})),
        ("layer.assign", json!({"ids": [b], "layers": ["Frozen"]})),
        ("layer.set", json!({"layer": "Frozen", "lock": true})),
    ] {
        w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    }
    w.rest();
    assert!(state(&w)["hyperlinks"].is_object(), "the dialog is still open");
    let steps = undo_steps(&w);
    type_and_ok(&mut w, WEB);
    assert!(state(&w)["hyperlinks"].is_null(), "{}", state(&w)["hyperlinks"]);
    assert_eq!(links_of(&mut w, a).len(), 1, "the shape on no locked layer was linked");
    assert!(links_of(&mut w, b).is_empty(), "the shape on the locked layer was not");
    assert_eq!(undo_steps(&w), steps + 1);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("1 shape") && notice.contains("locked layer") && notice.contains("skipped"), "{notice:?}");
}

/// Link is greyed with nothing selected, and live with one or more shapes; Field still needs one shape.
#[test]
fn link_is_live_for_one_or_more_shapes_and_greyed_for_none() {
    let (mut w, a, _) = two_selected();
    assert!(enabled(&w, "ribbon.Insert.HyperlinkInsert") && !enabled(&w, "ribbon.Insert.FieldInsert"));
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    assert!(enabled(&w, "ribbon.Insert.HyperlinkInsert"));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert!(!enabled(&w, "ribbon.Insert.HyperlinkInsert"), "Link is greyed out with nothing selected");
}

/// Pictures of Link with several shapes as DiaCraft draws it, written to the folder `MULTI_LINK_DUMP` names, for a person to look at: in a narrow and a wide window, at 100% and
/// 125%, in each theme, with the dialog open for two shapes, the address typed, the notice of a shape skipped, and the dialog of one shape beside them. Not a test of anything.
#[test]
#[ignore = "writes pictures of Link with several shapes to MULTI_LINK_DUMP, for a person to look at"]
fn a_look_at_link_with_several_shapes() {
    use diacraft_ui_egui::DiacraftApp;
    use diacraft_ui_egui::render_worker::bundled_drawer;

    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("MULTI_LINK_DUMP").expect("MULTI_LINK_DUMP names the folder to write to"));
    for (size, width) in [([640.0_f32, 480.0_f32], "narrow"), ([1280.0, 860.0], "wide")] {
        for (ppp, scale) in [(1.0_f32, "100"), (1.25, "125")] {
            for theme in ["light", "dark"] {
                let textures = Textures::default();
                let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
                let mut w = egui_kittest::Harness::builder()
                    .with_size(size)
                    .with_pixels_per_point(ppp)
                    .with_step_dt(1.0 / 60.0)
                    .renderer(textures.clone())
                    .build_eframe(|_| {
                        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
                    });
                w.rest();
                run_command(&mut w, "window.theme", json!({ "theme": theme }));
                let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{width}-{scale}-{theme}-{name}.png")), paint(w, &textures));
                let mut ids = Vec::new();
                for x in [3.0, 6.0] {
                    ids.push(
                        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0})).unwrap()["id"]
                            .as_u64()
                            .unwrap(),
                    );
                }
                run_command(&mut w, "edit.select", json!({"ids": ids}));
                run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
                run_command(&mut w, "window.hyperlinks", json!({}));
                shot(&w, "1-dialog-two-shapes");
                press(&mut w, "links.address");
                type_text(&mut w, WEB);
                shot(&w, "2-address-typed");
                for (command, params) in [
                    ("layer.add", json!({"name": "Frozen"})),
                    ("layer.assign", json!({"ids": [ids[1]], "layers": ["Frozen"]})),
                    ("layer.set", json!({"layer": "Frozen", "lock": true})),
                ] {
                    w.state_mut().execute(command, &params).unwrap();
                }
                press(&mut w, "links.ok");
                w.rest();
                shot(&w, "3-notice-one-skipped");
                run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
                run_command(&mut w, "window.hyperlinks", json!({}));
                shot(&w, "4-dialog-one-shape");
            }
        }
    }
}
