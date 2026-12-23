//! In the window: Review > Compare > Compare Drawings opens a dialog; OK compares the drawing on view with
//! another file off the window's thread and opens the Compare pane; choosing a line shows its page and selects its shape; the marks are the window's and are never in an export; Compare Again, the filters
//! and Close work; the Org Chart tab's Compare is the same dialog on positions only.
//!
//! The drawings are made by the commands a person uses: A (a rectangle, an ellipse and a connector between them) is saved as a file, and the drawing on view is A edited into B.

use std::sync::Arc;

use diacraft_engine::draw::shape_frame;
use diacraft_ui_egui::{DiacraftApp, ExportPicker, FilePicker, Pane};
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, edit_window_with, key, type_text};
use crate::host::file_host::Page;
use crate::support::{Rest, TempDir, Window, click, press, run_command};

/// The window on B, with A saved at `a`.
struct World {
    w: Window,
    _dir: TempDir,
    a: String,
    rect: u32,
    ellipse: u32,
    connector: u32,
    triangle: u32,
}

fn state(w: &Window) -> Value {
    w.state().window_state()["compareDrawings"].clone()
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn run(w: &mut Window, id: &str, params: Value) -> Value {
    w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

fn world() -> World {
    world_with(|app| app)
}

fn world_with(build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> World {
    let mut w = edit_window_with([1400.0, 900.0], build);
    let dir = TempDir::new("compare");
    let rect = id_of(&run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})));
    let ellipse = id_of(&run(&mut w, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 5.0, "y": 2.0})));
    run(&mut w, "shape.set_text", json!({"id": rect, "text": "Start"}));
    run(&mut w, "shape.set_text", json!({"id": ellipse, "text": "End"}));
    run(&mut w, "shapedata.define", json!({"id": rect, "fields": [{"label": "Cost", "type": "number", "value": 5}]}));
    let connector = id_of(&run(&mut w, "connector.add", json!({"from": {"id": rect}, "to": {"id": ellipse}})));
    let a = dir.file("a.vsdx").to_str().unwrap().to_owned();
    run(&mut w, "file.save_as", json!({"path": a}));
    run(&mut w, "shape.move", json!({"ids": [rect], "dx": 1.0, "dy": 0.0, "page": 1}));
    run(&mut w, "shapedata.set", json!({"id": rect, "row": "Cost", "value": 7}));
    run(&mut w, "shape.set_text", json!({"id": ellipse, "text": "Done"}));
    let triangle = id_of(&run(&mut w, "shape.drop", json!({"master": "triangle", "page": 1, "x": 5.0, "y": 5.0})));
    run(&mut w, "shape.delete", json!({"ids": [connector]}));
    run(&mut w, "page.rename", json!({"id": 1, "name": "Flow"}));
    w.rest();
    World { w, _dir: dir, a, rect, ellipse, connector, triangle }
}

fn open_dialog(w: &mut Window) {
    run_command(w, "window.tab", json!({"tab": "Review"}));
    let control = w.state().element("ribbon.Review.CompareDrawings").expect("Compare Drawings is drawn").clone();
    assert!(control.enabled, "Compare Drawings works with a drawing open");
    press(w, "ribbon.Review.CompareDrawings");
    w.rest();
}

/// The button opens the dialog; the path typed and OK open the pane with the items.
#[test]
fn compare_drawings_dialog_and_pane() {
    let mut world = world();
    let (revision, a) = (world.w.state().session().revision(), world.a.clone());
    assert!(state(&world.w).is_null(), "nothing of it is open to begin with");
    open_dialog(&mut world.w);
    let st = state(&world.w);
    assert_eq!((st["dialog"]["org"].clone(), st["dialog"]["this_is"].clone()), (json!(false), json!("newer")), "{st}");
    for name in ["compare.dialog", "compare.other", "compare.browse", "compare.newer", "compare.older", "compare.ok", "compare.cancel"] {
        assert!(world.w.state().element(name).is_some(), "{name} is drawn");
    }
    // OK with nothing typed says so and stays.
    press(&mut world.w, "compare.ok");
    world.w.rest();
    let st = state(&world.w);
    assert!(st["dialog"]["message"].as_str().is_some_and(|m| m.contains("Choose")), "{st}");
    assert!(world.w.state().element("compare.message").is_some());
    // The box takes the keyboard when it is clicked: the path typed and OK.
    press(&mut world.w, "compare.other");
    type_text(&mut world.w, &a);
    assert_eq!(state(&world.w)["dialog"]["other"], json!(a));
    press(&mut world.w, "compare.ok");
    world.w.rest();
    let st = state(&world.w);
    assert!(st["dialog"].is_null(), "OK closes the dialog: {st}");
    assert_eq!(st["running"], false);
    assert_eq!(st["pane"], true, "{st}");
    assert_eq!(st["run"]["this_is"], "newer");
    let kinds: Vec<&str> = st["run"]["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
    assert_eq!(kinds.first(), Some(&"page_renamed"), "{kinds:?}");
    for kind in ["moved", "data", "connections", "text", "shape_added", "shape_removed"] {
        assert!(kinds.contains(&kind), "{kind} is listed: {kinds:?}");
    }
    assert!(st["run"]["total"].as_u64().unwrap() >= 8, "{st}");
    for name in
        ["pane.compare", "compare.head", "compare.total", "compare.again", "compare.save", "compare.close", "compare.filter.added", "compare.item.0"]
    {
        assert!(world.w.state().element(name).is_some(), "{name} is drawn");
    }
    assert!(world.w.state().notice().is_some_and(|n| n.contains("change")), "{:?}", world.w.state().notice());
    assert_eq!(world.w.state().session().revision(), revision, "a comparison changes nothing of the drawing");
    // The head names both drawings and which is newer: the window state's `this_is` says the same.
    assert_eq!(state(&world.w)["run"]["this_is"], "newer");
}

/// The box of the drawing to compare with is a text box to a screen reader.
#[test]
fn the_box_of_the_drawing_to_compare_with_is_named_as_a_text_box() {
    let mut world = world();
    open_dialog(&mut world.w);
    world.w.get_by_role_and_label(Role::TextInput, "Drawing to compare it with");
}

/// Choosing a line shows its page and selects its shape.
#[test]
fn choosing_a_line_selects_its_shape_and_a_removed_shape_selects_nothing() {
    let mut world = world();
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let kinds: Vec<String> = state(&world.w)["run"]["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap().to_owned()).collect();
    let at = |kind: &str| kinds.iter().position(|k| k == kind).unwrap_or_else(|| panic!("no {kind} line in {kinds:?}"));
    press(&mut world.w, &format!("compare.item.{}", at("data")));
    world.w.rest();
    assert_eq!(world.w.state().window_state()["selection"], json!([world.rect]), "the Cost line selects the rectangle");
    assert_eq!(state(&world.w)["chosen"], json!(at("data")));
    press(&mut world.w, &format!("compare.item.{}", at("text")));
    world.w.rest();
    assert_eq!(world.w.state().window_state()["selection"], json!([world.ellipse]));
    // The connector is only in A: its line shows the page and selects nothing.
    press(&mut world.w, &format!("compare.item.{}", at("shape_removed")));
    world.w.rest();
    assert_eq!(world.w.state().window_state()["selection"], json!([]), "a removed shape is not in this drawing");
    // The command chooses by number and refuses a number the pane has no line for.
    run_command(&mut world.w, "window.compareDrawings", json!({"choose": at("moved")}));
    assert_eq!(world.w.state().window_state()["selection"], json!([world.rect]));
    assert!(world.w.state_mut().execute("window.compareDrawings", &json!({"choose": 9999})).is_err());
}

/// The marks: an outline round each shape with a change, a dashed one where a removed shape stood; they are the window's, and an export made with the pane open is the export made without it.
#[test]
fn the_marks_are_the_windows_and_an_export_has_none() {
    let mut world = world();
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let marks = state(&world.w)["run"]["marks"].as_array().unwrap().clone();
    let styles: Vec<&str> = marks.iter().map(|m| m["style"].as_str().unwrap()).collect();
    assert!(styles.contains(&"changed") && styles.contains(&"only_here") && styles.contains(&"only_there"), "{styles:?}");
    // The mark of the rectangle is its box on the page.
    let doc = world.w.state().session().document().unwrap();
    let frame = shape_frame(doc, 1, world.rect).unwrap();
    let round_rect = marks.iter().any(|m| {
        let b: Vec<f64> = m["box"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        m["style"] == "changed"
            && b[0] <= frame.x + 0.01
            && b[1] <= frame.y + 0.01
            && b[2] >= frame.x + frame.width - 0.01
            && b[3] >= frame.y + frame.height - 0.01
    });
    assert!(round_rect, "a changed mark holds the rectangle's box {frame:?}: {marks:?}");
    let dir = TempDir::new("compare-export");
    let (open_png, closed_png) = (dir.file("open.png"), dir.file("closed.png"));
    run(&mut world.w, "file.export", json!({"path": open_png.to_str().unwrap(), "page": 1}));
    run_command(&mut world.w, "window.compareDrawings", json!({"close": true}));
    assert!(state(&world.w).is_null(), "Close takes the marks away");
    run(&mut world.w, "file.export", json!({"path": closed_png.to_str().unwrap(), "page": 1}));
    assert_eq!(std::fs::read(&open_png).unwrap(), std::fs::read(&closed_png).unwrap(), "an export draws no outline");
    assert!(!world.w.state().pane_open(diacraft_ui_egui::Pane::Compare), "Close closes the pane");
}

/// How many shapes the last frame painted.
fn shapes_painted(w: &Window) -> usize {
    fn count(shape: &egui::Shape) -> usize {
        if let egui::Shape::Vec(shapes) = shape { shapes.iter().map(count).sum() } else { 1 }
    }
    w.output().shapes.iter().map(|clipped| count(&clipped.shape)).sum()
}

/// The dashed mark of a shape that is only in the other drawing is painted where it can be seen: a shape of 20,000 inches costs a frame no more than the window's size asks for.
#[test]
fn the_dashed_mark_of_a_huge_removed_shape_costs_no_more_than_the_window_shows() {
    let mut world = world();
    let dir = TempDir::new("compare-huge");
    let other = dir.file("huge.vsdx").to_str().unwrap().to_owned();
    run(&mut world.w, "sheet.set_cell", json!({"id": world.ellipse, "page": 1, "cell": "Width", "formula": "20000 in"}));
    run(&mut world.w, "file.save_as", json!({"path": other}));
    run(&mut world.w, "shape.delete", json!({"ids": [world.ellipse]}));
    run_command(&mut world.w, "view.zoom", json!({"percent": 100}));
    world.w.rest();
    let before = shapes_painted(&world.w);
    run_command(&mut world.w, "window.compareDrawings", json!({"other": other}));
    world.w.rest();
    let marks = state(&world.w)["run"]["marks"].clone();
    assert!(marks.as_array().unwrap().iter().any(|m| m["style"] == "only_there"), "the ellipse is marked: {marks}");
    let after = shapes_painted(&world.w);
    assert!(after < before + 5_000, "the marks of one shape are {} painted shapes a frame", after - before);
}

/// Compare Again runs the comparison again with what it asked, after edits; the filters hide the lines of a group.
#[test]
fn compare_again_sees_a_later_edit_and_a_filter_hides_its_lines() {
    let mut world = world();
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let before = state(&world.w)["run"]["total"].as_u64().unwrap();
    run(&mut world.w, "shape.set_text", json!({"id": world.rect, "text": "Changed again"}));
    world.w.rest();
    press(&mut world.w, "compare.again");
    world.w.rest();
    let after = state(&world.w)["run"]["total"].as_u64().unwrap();
    assert_eq!(after, before + 1, "the new text of the rectangle is one more change");
    // Added: the triangle's line goes when the filter is off, and comes back when it is on.
    let kinds: Vec<String> = state(&world.w)["run"]["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap().to_owned()).collect();
    let added = kinds.iter().position(|k| k == "shape_added").unwrap();
    assert!(world.w.state().element(&format!("compare.item.{added}")).is_some());
    press(&mut world.w, "compare.filter.added");
    world.w.rest();
    assert!(world.w.state().element(&format!("compare.item.{added}")).is_none(), "the Added filter is off");
    assert_eq!(state(&world.w)["hidden"], json!(["added"]));
    let marks = state(&world.w)["run"]["marks"].as_array().unwrap().len();
    press(&mut world.w, "compare.filter.added");
    world.w.rest();
    assert!(world.w.state().element(&format!("compare.item.{added}")).is_some());
    assert!(state(&world.w)["run"]["marks"].as_array().unwrap().len() > marks, "a mark goes with its line");
    let _ = (world.triangle, world.connector);
}

/// Close while a comparison runs ends it for the window: its answer does not open the pane again.
#[test]
fn close_while_a_comparison_runs_leaves_the_pane_closed() {
    let mut world = world();
    let a = world.a.clone();
    run(&mut world.w, "window.compareDrawings", json!({"other": a}));
    // The frame that starts the comparison on its thread.
    world.w.step();
    run(&mut world.w, "window.compareDrawings", json!({"close": true}));
    world.w.rest();
    assert!(!world.w.state().pane_open(diacraft_ui_egui::Pane::Compare), "the answer opened the pane that was closed: {}", state(&world.w));
}

/// The window of a browser, on B: a comparison of it runs two frames after it is asked, so that what a person does meanwhile comes first.
/// A is compared once, which opens the pane with none before it, and then B gets one more shape. The number is the total of that comparison.
fn compared_once() -> (World, u64) {
    let mut world = world_with(|app| app.with_file_host(Page::new()));
    let a = world.a.clone();
    run(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    assert!(world.w.state().pane_open(Pane::Compare), "a first comparison opens the pane: {}", state(&world.w));
    let total = state(&world.w)["run"]["total"].as_u64().unwrap();
    run(&mut world.w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 8.0}));
    world.w.rest();
    (world, total)
}

/// The pane's X while Compare Again runs takes the pane away for good: the answer keeps the new comparison and opens nothing.
#[test]
fn the_x_of_the_pane_while_compare_again_runs_leaves_the_pane_closed() {
    let (mut world, total) = compared_once();
    run(&mut world.w, "window.compareDrawings", json!({"again": true}));
    world.w.step();
    world.w.get_by_label("Close Compare").click_accesskit();
    world.w.step();
    assert_eq!(state(&world.w)["running"], true, "the pane is closed while the comparison runs: {}", state(&world.w));
    world.w.rest();
    assert!(!world.w.state().pane_open(Pane::Compare), "the answer opened the pane that was closed: {}", state(&world.w));
    assert_eq!(state(&world.w)["run"]["total"].as_u64(), Some(total + 1), "the new comparison is kept: {}", state(&world.w));
}

/// The command that hides the pane while Compare Again runs does what the X does.
#[test]
fn hiding_the_pane_while_compare_again_runs_leaves_the_pane_closed() {
    let (mut world, total) = compared_once();
    run(&mut world.w, "window.compareDrawings", json!({"again": true}));
    world.w.step();
    run(&mut world.w, "window.pane", json!({"pane": "compare", "shown": false}));
    assert_eq!(state(&world.w)["running"], true, "the pane is closed while the comparison runs: {}", state(&world.w));
    world.w.rest();
    assert!(!world.w.state().pane_open(Pane::Compare), "the answer opened the pane that was closed: {}", state(&world.w));
    assert_eq!(state(&world.w)["run"]["total"].as_u64(), Some(total + 1), "the new comparison is kept: {}", state(&world.w));
}

/// "Comparing the drawings..." is a notice of work: it stays while the comparison runs and goes when the answer comes.
#[test]
fn the_notice_of_a_comparison_stays_while_it_runs() {
    let mut world = world_with(|app| app.with_file_host(Page::new()));
    let a = world.a.clone();
    run(&mut world.w, "window.compareDrawings", json!({"other": a}));
    // The frame that starts the comparison, and one more.
    world.w.step();
    world.w.step();
    assert_eq!(state(&world.w)["running"], true, "the comparison has not answered: {}", state(&world.w));
    assert_eq!(world.w.state().notice(), Some("Comparing the drawings..."));
    world.w.rest();
    assert!(
        world.w.state().notice().is_some_and(|n| n != "Comparing the drawings..."),
        "the answer takes the notice's place: {:?}",
        world.w.state().notice()
    );
}

/// Cancel in the dialog while the comparison of its OK runs ends it for the window: its answer opens no pane. A comparison the dialog did not ask for goes on.
#[test]
fn cancel_while_the_comparison_of_ok_runs_leaves_the_pane_closed() {
    let mut world = world();
    open_dialog(&mut world.w);
    press(&mut world.w, "compare.other");
    type_text(&mut world.w, &world.a.clone());
    let ok = world.w.state().element("compare.ok").expect("OK is drawn").rect.center();
    click(&mut world.w, ok);
    // The frame that starts the comparison is the one that takes the key.
    key(&mut world.w, Key::Escape, Modifiers::NONE);
    assert!(state(&world.w).is_null(), "the answer opened the pane after Cancel: {}", state(&world.w));
    assert!(!world.w.state().pane_open(diacraft_ui_egui::Pane::Compare));
    // Compare Again runs, and the dialog is opened and cancelled over it: the pane has the new answer.
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let before = state(&world.w)["run"]["total"].as_u64().unwrap();
    run(&mut world.w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 8.0}));
    run(&mut world.w, "window.compareDrawings", json!({"again": true}));
    run(&mut world.w, "window.compareDrawings", json!({}));
    key(&mut world.w, Key::Escape, Modifiers::NONE);
    let st = state(&world.w);
    assert!(st["dialog"].is_null() && st["run"]["total"].as_u64().unwrap() > before, "{st}");
}

/// Close while Save Results compares again: the file is written and said, and the pane stays closed.
#[test]
fn close_while_the_results_are_saved_writes_the_file_and_leaves_the_pane_closed() {
    let mut world = world();
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let target = world._dir.file("changes.csv");
    run(&mut world.w, "window.compareDrawings", json!({"results": target.to_str().unwrap()}));
    world.w.step();
    run(&mut world.w, "window.compareDrawings", json!({"close": true}));
    world.w.rest();
    assert!(target.exists(), "the results were asked for");
    assert!(world.w.state().notice().is_some_and(|said| said.contains("Saved changes.csv")), "{:?}", world.w.state().notice());
    assert!(!world.w.state().pane_open(diacraft_ui_egui::Pane::Compare), "the answer opened the pane that was closed: {}", state(&world.w));
}

/// Cancel, Escape and a path that is no drawing: nothing is compared, and the dialog says why.
#[test]
fn cancel_and_escape_compare_nothing_and_a_missing_file_is_told_in_the_dialog() {
    let mut world = world();
    open_dialog(&mut world.w);
    press(&mut world.w, "compare.cancel");
    world.w.rest();
    assert!(state(&world.w).is_null());
    open_dialog(&mut world.w);
    key(&mut world.w, Key::Escape, Modifiers::NONE);
    assert!(state(&world.w).is_null(), "Escape is Cancel");
    open_dialog(&mut world.w);
    type_text(&mut world.w, "/no/such/folder/nothing.vsdx");
    press(&mut world.w, "compare.ok");
    world.w.rest();
    let st = state(&world.w);
    assert!(st["dialog"].is_object() && st["run"].is_null(), "the dialog stays: {st}");
    assert!(st["dialog"]["message"].as_str().is_some_and(|m| m.contains("not compared")), "{st}");
    // Compare type: the older choice is kept in the dialog.
    press(&mut world.w, "compare.older");
    assert_eq!(state(&world.w)["dialog"]["this_is"], "older");
}

/// A chosen name that is not Unicode is refused in words, for the drawing to compare with and for the results' file: the nearest text would name another file.
#[cfg(unix)]
#[test]
fn a_chosen_name_that_is_not_unicode_is_refused_and_no_other_name_is_used() {
    use std::os::unix::ffi::OsStringExt;

    let folder = TempDir::new("compare-not-text");
    let named = |bytes: &[u8]| folder.file("x").with_file_name(std::ffi::OsString::from_vec(bytes.to_vec()));
    let (drawing, results) = (named(b"old\xff.vsdx"), named(b"changes\xff.csv"));
    let other: FilePicker = Arc::new(move || Some(drawing.clone()));
    let save: ExportPicker = Arc::new(move |_| Some(results.clone()));
    let mut world = world_with(|app| app.with_compare_pickers(other, save));
    open_dialog(&mut world.w);
    press(&mut world.w, "compare.browse");
    world.w.rest();
    let st = state(&world.w);
    assert_eq!(st["dialog"]["message"], "The name of the chosen drawing is not text DiaCraft can use, so it cannot be compared.", "{st}");
    assert_eq!(st["dialog"]["other"], "", "{st}");
    key(&mut world.w, Key::Escape, Modifiers::NONE);
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    press(&mut world.w, "compare.save");
    world.w.rest();
    assert_eq!(world.w.state().notice(), Some("The name of the chosen file is not text DiaCraft can use, so the results were not saved."));
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0, "nothing was written under another name");
    assert_eq!(world.w.state().ui_panics(), 0);
}

/// A chooser that fails (panics) is said, not taken for Cancel.
#[test]
fn a_compare_chooser_that_fails_is_said_and_does_not_look_like_cancel() {
    let failing: FilePicker = Arc::new(|| panic!("the dialog could not be started"));
    let cancelling: ExportPicker = Arc::new(|_| None);
    let mut world = world_with(|app| app.with_compare_pickers(failing, cancelling));
    open_dialog(&mut world.w);
    press(&mut world.w, "compare.browse");
    world.w.rest();
    let st = state(&world.w);
    assert_eq!(st["dialog"]["message"], "The file chooser closed.", "{st}");
    assert_eq!(st["dialog"]["other"], "", "no file was chosen: {st}");
    assert_eq!(world.w.state().ui_panics(), 0);
}

/// Save Results' chooser that fails says so instead of closing as Cancel does.
#[test]
fn a_save_results_chooser_that_fails_is_said_and_does_not_look_like_cancel() {
    let other: FilePicker = Arc::new(|| None);
    let failing: ExportPicker = Arc::new(|_| panic!("the dialog could not be started"));
    let mut world = world_with(|app| app.with_compare_pickers(other, failing));
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    assert!(state(&world.w)["run"].is_object(), "{}", state(&world.w));
    press(&mut world.w, "compare.save");
    world.w.rest();
    assert_eq!(world.w.state().notice(), Some("The file chooser closed."));
    assert!(state(&world.w)["run"].is_object(), "the comparison stays");
    assert_eq!(world.w.state().ui_panics(), 0);
}

/// F1 on the dialog and its help button name the dialog `compare` and open the topic's section on it.
#[test]
fn help_on_the_dialog_opens_its_section_of_the_topic() {
    let mut world = world();
    open_dialog(&mut world.w);
    key(&mut world.w, Key::F1, Modifiers::NONE);
    let help = world.w.state().window_state()["help"].clone();
    assert_eq!(
        (help["context"].as_str(), help["topic"].as_str(), help["anchor"].as_str()),
        (Some("dialog:compare"), Some("compare-drawings"), Some("compare")),
        "{help}"
    );
    run_command(&mut world.w, "window.help", json!({"close": true}));
    press(&mut world.w, "dialog.help.compare");
    world.w.rest();
    let help = world.w.state().window_state()["help"].clone();
    assert_eq!((help["open"].as_bool(), help["context"].as_str()), (Some(true), Some("dialog:compare")), "{help}");
    assert!(state(&world.w)["dialog"].is_object(), "the dialog stays open");
}

/// The command's refusals, in words, and its results path.
#[test]
fn the_command_refuses_what_it_cannot_do_in_words() {
    let mut world = world();
    for params in [
        json!({"scope": "everything"}),
        json!({"this_is": "sideways"}),
        json!({"choose": 0}),
        json!({"again": true}),
        json!({"other": 5}),
        json!({"other": " "}),
    ] {
        let e = world.w.state_mut().execute("window.compareDrawings", &params).unwrap_err().to_string();
        assert!(!e.is_empty(), "{params}");
    }
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a, "this_is": "older"}));
    world.w.rest();
    assert_eq!(state(&world.w)["run"]["this_is"], "older");
    let e = world.w.state_mut().execute("window.compareDrawings", &json!({"results": "changes.txt"})).unwrap_err().to_string();
    assert!(e.contains(".csv"), "{e}");
}

/// Save Results has a file dialog of its own, and one file dialog is open at a time: Open waits until it is closed.
#[test]
fn open_waits_while_the_chooser_of_save_results_is_up() {
    let (shown, up) = std::sync::mpsc::channel();
    let (close, closed) = std::sync::mpsc::channel::<()>();
    let closed = std::sync::Mutex::new(closed);
    let results: ExportPicker = Arc::new(move |_| {
        shown.send(()).unwrap();
        // Up until the test closes it, or for 20 s, so that a failing test ends.
        closed.lock().unwrap().recv_timeout(std::time::Duration::from_secs(20)).ok();
        None
    });
    let other: FilePicker = Arc::new(|| None);
    let open: FilePicker = Arc::new(|| None);
    let mut world = world_with(|app| app.with_compare_pickers(other, results).with_file_picker(open));
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    assert!(world.w.state().can_pick_file(), "no file dialog is open yet");
    press(&mut world.w, "compare.save");
    world.w.rest_holding();
    up.recv_timeout(std::time::Duration::from_secs(20)).expect("the chooser of Save Results is up");
    let open_can_be_used = world.w.state().can_pick_file();
    close.send(()).unwrap();
    world.w.rest();
    assert!(!open_can_be_used, "Open shows a second file dialog while the chooser of Save Results is up");
    assert!(world.w.state().can_pick_file(), "Open works again once the chooser is closed");
}

/// In the window: Save Results is the comparison again with `results`, which writes the items of the pane as a CSV file and leaves the pane as it was.
#[test]
fn save_results_writes_the_items_of_the_pane_as_csv_and_keeps_the_pane() {
    let mut world = world();
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let rows = state(&world.w)["run"]["rows"].as_u64().unwrap();
    assert!(rows >= 8, "the items: {rows}");
    let target = world._dir.file("changes.csv");
    run_command(&mut world.w, "window.compareDrawings", json!({"results": target.to_str().unwrap()}));
    world.w.rest();
    let bytes = std::fs::read(&target).expect("Save Results wrote the file");
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF], "a byte order mark first");
    let body = std::str::from_utf8(&bytes[3..]).expect("UTF-8");
    let records: Vec<&str> = body.split("\r\n").take_while(|r| !r.is_empty()).collect();
    assert_eq!(records[0], "Page,Shape ID,Shape name,Shape text,Kind,Item,Was,Now");
    assert_eq!(u64::try_from(records.len()).unwrap(), rows + 1, "one record for each item of the pane");
    assert_eq!(state(&world.w)["run"]["rows"].as_u64(), Some(rows), "the pane is as it was");
}

/// The Save dialog asked about the name as typed; the window adds `.csv` to a name that lacks it, so it asks about the file of that name before it writes one byte.
#[test]
fn save_results_asks_before_it_replaces_the_csv_file_of_a_name_it_added_the_type_to() {
    let dir = TempDir::new("compare-results-replace");
    let chosen = dir.file("plan");
    let results: ExportPicker = Arc::new(move |_| Some(chosen.clone()));
    let other: FilePicker = Arc::new(|| None);
    let mut world = world_with(|app| app.with_compare_pickers(other, results));
    let a = world.a.clone();
    run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
    world.w.rest();
    let target = dir.file("plan.csv");
    std::fs::write(&target, "mine").unwrap();
    press(&mut world.w, "compare.save");
    world.w.rest();
    assert_eq!(std::fs::read(&target).unwrap(), b"mine", "nothing is written before the person answers");
    assert!(world.w.state().element("replace.replace").is_some(), "the window asks about the file that is there");
    press(&mut world.w, "replace.cancel");
    world.w.rest();
    assert_eq!(std::fs::read(&target).unwrap(), b"mine", "Cancel writes nothing");
    assert!(world.w.state().element("replace.replace").is_none(), "and the question is gone");
    press(&mut world.w, "compare.save");
    world.w.rest();
    press(&mut world.w, "replace.replace");
    world.w.rest();
    let bytes = std::fs::read(&target).unwrap();
    assert!(bytes.starts_with(b"\xEF\xBB\xBFPage,Shape ID"), "Replace writes the items as CSV: {bytes:?}");
}

/// The question is about a comparison: it goes when a program closes the pane, or replaces the drawing, and Replace could not write another comparison over the file.
#[test]
fn the_question_about_save_results_goes_with_the_comparison_it_is_about() {
    let dir = TempDir::new("compare-results-gone");
    let chosen = dir.file("plan");
    let results: ExportPicker = Arc::new(move |_| Some(chosen.clone()));
    let other: FilePicker = Arc::new(|| None);
    let mut world = world_with(|app| app.with_compare_pickers(other, results));
    let a = world.a.clone();
    let target = dir.file("plan.csv");
    std::fs::write(&target, "mine").unwrap();
    for gone in [("window.compareDrawings", json!({"close": true})), ("file.new", json!({}))] {
        run_command(&mut world.w, "window.compareDrawings", json!({"other": a}));
        world.w.rest();
        press(&mut world.w, "compare.save");
        world.w.rest();
        assert!(world.w.state().element("replace.replace").is_some(), "the window asks, before {}", gone.0);
        run(&mut world.w, gone.0, gone.1.clone());
        world.w.rest();
        assert!(world.w.state().element("replace.replace").is_none(), "the question goes with {} {}", gone.0, gone.1);
        assert_eq!(std::fs::read(&target).unwrap(), b"mine", "{}", gone.0);
    }
}

/// Org Chart > Organization Data > Compare opens the same dialog titled Compare Organization Data; its pane lists positions and no connectors.
#[test]
fn v11_the_org_chart_compare_lists_the_positions_that_changed() {
    let mut w = edit_window([1400.0, 900.0]);
    let dir = TempDir::new("compare-org");
    let put = |w: &mut Window, master: &str, at: (f64, f64)| {
        id_of(&run(w, "shape.drop", json!({"master": format!("orgchart.{master}"), "page": 1, "x": at.0, "y": at.1})))
    };
    // A position dropped onto another reports to it.
    let centre = |w: &Window, id: u32| {
        let corners = diacraft_engine::draw::shape_corners(w.state().session().document().unwrap(), 1, id).unwrap();
        (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0)
    };
    let ana = put(&mut w, "executive", (4.25, 9.5));
    let at = centre(&w, ana);
    let bo = put(&mut w, "manager", at);
    let at = centre(&w, ana);
    let cy = put(&mut w, "manager", at);
    for (id, name) in [(ana, "Ana"), (bo, "Bo"), (cy, "Cy")] {
        run(&mut w, "shapedata.set", json!({"id": id, "row": "Name", "value": name}));
    }
    let a = dir.file("v1.vsdx").to_str().unwrap().to_owned();
    run(&mut w, "file.save_as", json!({"path": a}));
    run(&mut w, "orgchart.link", json!({"id": cy, "manager": bo}));
    run(&mut w, "shapedata.set", json!({"id": bo, "row": "Title", "value": "Lead"}));
    let at = centre(&w, ana);
    let di = put(&mut w, "manager", at);
    run(&mut w, "shapedata.set", json!({"id": di, "row": "Name", "value": "Di"}));
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    press(&mut w, "ribbon.Org Chart.OrgChartDataCompare");
    w.rest();
    let st = state(&w);
    assert_eq!(st["dialog"]["org"], true, "{st}");
    type_text(&mut w, &a);
    press(&mut w, "compare.ok");
    w.rest();
    let st = state(&w);
    assert_eq!(st["run"]["org"], true);
    let kinds: Vec<&str> = st["run"]["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
    assert_eq!(kinds, ["title", "reports_to", "position_added"], "{st}");
    assert!(w.state().pane_layout().iter().any(|space| space.contains(&"compare")));
}

/// Pictures of the window for a person to look at: the dialog, then the pane over the page with the marks, in each theme. Not a test of anything.
#[test]
#[ignore = "writes pictures of Compare Drawings to COMPARE_DUMP, for a person to look at"]
fn a_look_at_compare_drawings() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("COMPARE_DUMP").expect("COMPARE_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 800.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let dir_files = TempDir::new("compare-look");
        let rect = id_of(&run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 6.0})));
        let ellipse = id_of(&run(&mut w, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 5.0, "y": 6.0})));
        run(&mut w, "shape.set_text", json!({"id": rect, "text": "Start"}));
        run(&mut w, "shape.set_text", json!({"id": ellipse, "text": "End"}));
        run(&mut w, "shapedata.define", json!({"id": rect, "fields": [{"label": "Cost", "type": "number", "value": 5}]}));
        let connector = id_of(&run(&mut w, "connector.add", json!({"from": {"id": rect}, "to": {"id": ellipse}})));
        let a = dir_files.file("a.vsdx").to_str().unwrap().to_owned();
        run(&mut w, "file.save_as", json!({"path": a}));
        run(&mut w, "shape.move", json!({"ids": [rect], "dx": 1.0, "dy": 0.0, "page": 1}));
        run(&mut w, "shapedata.set", json!({"id": rect, "row": "Cost", "value": 7}));
        run(&mut w, "shape.set_text", json!({"id": ellipse, "text": "Done"}));
        run(&mut w, "shape.drop", json!({"master": "triangle", "page": 1, "x": 5.0, "y": 3.0}));
        run(&mut w, "shape.delete", json!({"ids": [connector]}));
        run(&mut w, "page.rename", json!({"id": 1, "name": "Flow"}));
        w.rest();
        run_command(&mut w, "window.tab", json!({"tab": "Review"}));
        w.rest();
        save_png(&dir.join(format!("{theme}-ribbon.png")), paint(&w, &textures));
        run_command(&mut w, "window.compareDrawings", json!({}));
        w.rest();
        type_text(&mut w, &a);
        save_png(&dir.join(format!("{theme}-dialog.png")), paint(&w, &textures));
        press(&mut w, "compare.ok");
        w.rest();
        save_png(&dir.join(format!("{theme}-pane.png")), paint(&w, &textures));
    }
}
