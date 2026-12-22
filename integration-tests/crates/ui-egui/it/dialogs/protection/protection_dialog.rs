//! Developer › Shape Design › Protection: a person can set the Protection locks.
//! The dialog opens on the selection with a box for each of the 19 locks, ticked, clear or mixed; OK
//! sends one `shape.protect` with what changed, one undo step; All and None tick and clear the 19, and Cancel and Escape write nothing.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use egui::{Key, Modifiers};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::{edit_window, key};
use crate::support::{Rest, Window, press, run_command};

/// The words of the 19 boxes, in the dialog's order (the reference's left column, then its right), and their cells.
const BOXES: [(&str, &str); 19] = [
    ("width", "LockWidth"),
    ("height", "LockHeight"),
    ("aspect", "LockAspect"),
    ("move_x", "LockMoveX"),
    ("move_y", "LockMoveY"),
    ("rotate", "LockRotate"),
    ("begin", "LockBegin"),
    ("end", "LockEnd"),
    ("replace", "LockReplace"),
    ("text_edit", "LockTextEdit"),
    ("format", "LockFormat"),
    ("select", "LockSelect"),
    ("delete", "LockDelete"),
    ("from_group_format", "LockFromGroupFormat"),
    ("theme_colors", "LockThemeColors"),
    ("theme_effects", "LockThemeEffects"),
    ("theme_connectors", "LockThemeConnectors"),
    ("theme_fonts", "LockThemeFonts"),
    ("theme_index", "LockThemeIndex"),
];

/// The reference's left column (9) and right column (10), top to bottom.
const LEFT: [&str; 9] = ["width", "height", "aspect", "move_x", "move_y", "rotate", "begin", "end", "replace"];
const RIGHT: [&str; 10] = [
    "text_edit",
    "format",
    "select",
    "delete",
    "from_group_format",
    "theme_colors",
    "theme_effects",
    "theme_connectors",
    "theme_fonts",
    "theme_index",
];

/// A window on a drawing with two rectangles, the first selected. → the window and the two ids.
fn two_shapes() -> (Window, u32, u32) {
    let mut w = edit_window([1280.0, 860.0]);
    let id = |w: &mut Window, x: f64| {
        let answer = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0})).unwrap();
        u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
    };
    let a = id(&mut w, 3.0);
    let b = id(&mut w, 7.0);
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    (w, a, b)
}

/// The value of the cell `cell` of shape `id` of page 1 as it resolves, 0 when nothing holds it.
fn cell(w: &Window, id: u32, cell: &str) -> f64 {
    let d = w.state().session().document().unwrap();
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(d).resolve(&sheet, &CellAddr::direct(cell)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn dialog(w: &Window) -> Json {
    w.state().window_state()["protection"].clone()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The ribbon's Protection button opens the dialog on the selection, with the 19 boxes in their order, All, None, OK and Cancel; it is greyed with nothing selected.
#[test]
fn the_ribbon_button_opens_the_dialog_with_the_nineteen_boxes_in_order() {
    let (mut w, _, _) = two_shapes();
    run_command(&mut w, "window.developer", json!({"on": true}));
    run_command(&mut w, "window.tab", json!({"tab": "Developer"}));
    assert!(w.state().element("ribbon.Developer.ShapeProtection").unwrap().enabled, "a shape is selected");
    press(&mut w, "ribbon.Developer.ShapeProtection");
    w.rest();
    assert!(dialog(&w).is_object(), "the dialog is open");
    let names: Vec<String> = crate::support::elements_named(&w, "protection.box.").into_iter().map(|(name, ..)| name).collect();
    let want: Vec<String> = BOXES.iter().map(|(word, _)| format!("protection.box.{word}")).collect();
    assert_eq!(names, want);
    for name in ["protection.all", "protection.none", "protection.ok", "protection.cancel"] {
        assert!(w.state().element(name).is_some_and(|e| e.enabled), "{name}");
    }
    for (word, _) in BOXES {
        assert_eq!(dialog(&w)["locks"][word], false, "{word}: a new shape has no lock");
    }
    press(&mut w, "protection.cancel");
    assert!(dialog(&w).is_null());
    // Nothing selected: the button is greyed and the command says why.
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert!(!w.state().element("ribbon.Developer.ShapeProtection").unwrap().enabled);
    let refused = w.state_mut().execute("window.protection", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("nothing is selected"), "{refused}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The brief's kittest: opened wide, the boxes stand in the reference's two columns. Read from their bounds, the left column is Width to From
/// replacement, top to bottom, and the right is Text to From theme index: From replacement ninth on the left, Text first on the right, and From theme connectors above
/// From theme fonts.
#[test]
fn the_boxes_stand_in_the_reference_two_columns() {
    let (mut w, _, _) = two_shapes();
    run_command(&mut w, "window.protection", json!({}));
    w.rest();
    assert!(dialog(&w).is_object(), "the dialog is open");
    let boxes = crate::support::elements_named(&w, "protection.box.");
    assert_eq!(boxes.len(), 19, "the 19 boxes");
    let x = |r: &egui::Rect| r.center().x;
    let lo = boxes.iter().map(|(_, r, _)| x(r)).fold(f32::INFINITY, f32::min);
    let hi = boxes.iter().map(|(_, r, _)| x(r)).fold(f32::NEG_INFINITY, f32::max);
    let split = (lo + hi) / 2.0;
    let word = |(name, ..): &(String, egui::Rect, bool)| name.trim_start_matches("protection.box.").to_owned();
    let (mut left, mut right): (Vec<_>, Vec<_>) = boxes.iter().partition(|(_, r, _)| x(r) < split);
    left.sort_by(|a, b| a.1.center().y.total_cmp(&b.1.center().y));
    right.sort_by(|a, b| a.1.center().y.total_cmp(&b.1.center().y));
    let left: Vec<String> = left.iter().map(|item| word(item)).collect();
    let right: Vec<String> = right.iter().map(|item| word(item)).collect();
    let want = |column: &[&str]| column.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(left, want(&LEFT), "the left column, top to bottom");
    assert_eq!(right, want(&RIGHT), "the right column, top to bottom");
    assert_eq!(left.get(8).map(String::as_str), Some("replace"), "From replacement is ninth in the left column");
    assert_eq!(right.first().map(String::as_str), Some("text_edit"), "Text is first in the right column");
    let row = |word: &str| boxes.iter().find(|item| item.0 == format!("protection.box.{word}")).map(|item| item.1.center().y);
    assert!(
        row("theme_connectors") < row("theme_fonts"),
        "From theme connectors stands above From theme fonts: {:?} then {:?}",
        row("theme_connectors"),
        row("theme_fonts")
    );
    assert_eq!(w.state().ui_panics(), 0);
}

/// The brief's kittest: open the dialog on a shape, tick Width and X position, press OK, and read the cells: one undo step, "Protection", and nothing else written.
#[test]
fn ticking_width_and_x_position_and_ok_sets_those_two_locks_in_one_undo_step() {
    let (mut w, a, b) = two_shapes();
    let before = steps(&w);
    run_command(&mut w, "window.protection", json!({}));
    press(&mut w, "protection.box.width");
    press(&mut w, "protection.box.move_x");
    assert_eq!(dialog(&w)["locks"]["width"], true);
    assert_eq!(dialog(&w)["locks"]["move_x"], true);
    press(&mut w, "protection.ok");
    w.rest();
    assert!(dialog(&w).is_null(), "OK closes it");
    for (word, name) in BOXES {
        let want = if matches!(word, "width" | "move_x") { 1.0 } else { 0.0 };
        assert_eq!(cell(&w, a, name), want, "{name}");
        assert_eq!(cell(&w, b, name), 0.0, "the shape not selected: {name}");
    }
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Protection"));
    // Opened again, the dialog shows the locks; OK with nothing changed writes nothing.
    run_command(&mut w, "window.protection", json!({}));
    assert_eq!(dialog(&w)["locks"]["width"], true);
    assert_eq!(dialog(&w)["locks"]["height"], false);
    press(&mut w, "protection.ok");
    assert_eq!(steps(&w), before + 1, "nothing changed, no step");
    // Undo takes the locks back.
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!((cell(&w, a, "LockWidth"), cell(&w, a, "LockMoveX")), (0.0, 0.0));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two shapes that differ: the box shows mixed, OK with it left alone writes nothing, and a press ticks it for both.
#[test]
fn a_lock_the_shapes_differ_in_shows_mixed_and_a_press_ticks_it_for_all() {
    let (mut w, a, b) = two_shapes();
    w.state_mut().execute("shape.protect", &json!({"ids": [a], "locks": {"height": true, "delete": true}})).unwrap();
    w.state_mut().execute("shape.protect", &json!({"ids": [b], "locks": {"delete": true}})).unwrap();
    w.rest();
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    let before = steps(&w);
    run_command(&mut w, "window.protection", json!({}));
    assert_eq!(dialog(&w)["locks"]["height"], "mixed");
    assert_eq!(dialog(&w)["locks"]["delete"], true, "both have it");
    assert_eq!(dialog(&w)["locks"]["width"], false, "neither has it");
    press(&mut w, "protection.ok");
    assert_eq!(steps(&w), before, "a mixed box left alone changes nothing");
    assert_eq!((cell(&w, a, "LockHeight"), cell(&w, b, "LockHeight")), (1.0, 0.0));
    run_command(&mut w, "window.protection", json!({}));
    press(&mut w, "protection.box.height");
    assert_eq!(dialog(&w)["locks"]["height"], true, "a press on a mixed box ticks it");
    press(&mut w, "protection.ok");
    assert_eq!((cell(&w, a, "LockHeight"), cell(&w, b, "LockHeight")), (1.0, 1.0));
    assert_eq!(steps(&w), before + 1);
    assert_eq!(w.state().ui_panics(), 0);
}

/// All ticks the 19; None clears the 19 and leaves the six locks that have no box (here `LockCalcWH` and `LockVtxEdit`) as they were.
#[test]
fn all_ticks_the_nineteen_and_none_clears_them_and_leaves_the_locks_with_no_box() {
    let (mut w, a, _) = two_shapes();
    w.state_mut().execute("shape.protect", &json!({"ids": [a], "locks": {"calc_wh": true, "vtx_edit": true}})).unwrap();
    w.rest();
    run_command(&mut w, "window.protection", json!({}));
    press(&mut w, "protection.all");
    for (word, _) in BOXES {
        assert_eq!(dialog(&w)["locks"][word], true, "{word}");
    }
    press(&mut w, "protection.ok");
    for (_, name) in BOXES {
        assert_eq!(cell(&w, a, name), 1.0, "{name}");
    }
    run_command(&mut w, "window.protection", json!({}));
    press(&mut w, "protection.none");
    press(&mut w, "protection.ok");
    for (_, name) in BOXES {
        assert_eq!(cell(&w, a, name), 0.0, "{name}");
    }
    assert_eq!((cell(&w, a, "LockCalcWH"), cell(&w, a, "LockVtxEdit")), (1.0, 1.0), "None leaves the locks that have no box");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Cancel and Escape drop what was ticked; Enter with no control focused is OK.
#[test]
fn cancel_and_escape_write_nothing_and_enter_is_ok() {
    let (mut w, a, _) = two_shapes();
    let before = steps(&w);
    run_command(&mut w, "window.protection", json!({}));
    press(&mut w, "protection.box.rotate");
    press(&mut w, "protection.cancel");
    assert!(dialog(&w).is_null());
    run_command(&mut w, "window.protection", json!({}));
    press(&mut w, "protection.box.rotate");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null());
    assert_eq!((cell(&w, a, "LockRotate"), steps(&w)), (0.0, before));
    // Enter with nothing focused is OK: nothing was changed, so nothing is written.
    run_command(&mut w, "window.protection", json!({}));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "Enter is OK");
    assert_eq!(steps(&w), before, "nothing was changed");
    // `close` closes it without writing.
    run_command(&mut w, "window.protection", json!({}));
    press(&mut w, "protection.box.rotate");
    run_command(&mut w, "window.protection", json!({"close": true}));
    assert!(dialog(&w).is_null());
    assert_eq!((cell(&w, a, "LockRotate"), steps(&w)), (0.0, before));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the dialog, written to the folder `PROTECTION_DUMP` names, for a person to look at: on one new shape, after Width and X position are ticked, on two shapes that
/// differ (mixed boxes), and in a narrow window (one column). Not a test of anything.
#[test]
#[ignore = "writes pictures of the window to PROTECTION_DUMP, for a person to look at"]
fn a_look_at_the_protection_dialog() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PROTECTION_DUMP").expect("PROTECTION_DUMP names the folder to write to"));
    let look = |size: [f32; 2]| {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = egui_kittest::Harness::builder()
            .with_size(size)
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let mut ids = Vec::new();
        for x in [3.0, 7.0] {
            let answer = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0})).unwrap();
            ids.push(answer["id"].as_u64().unwrap());
        }
        run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
        run_command(&mut w, "window.developer", json!({"on": true}));
        run_command(&mut w, "window.tab", json!({"tab": "Developer"}));
        (w, textures, ids)
    };
    let (mut w, textures, ids) = look([1280.0, 860.0]);
    run_command(&mut w, "window.protection", json!({}));
    save_png(&dir.join("1-protection-on-a-new-shape.png"), paint(&w, &textures));
    press(&mut w, "protection.box.width");
    press(&mut w, "protection.box.move_x");
    save_png(&dir.join("2-width-and-x-position-ticked.png"), paint(&w, &textures));
    press(&mut w, "protection.ok");
    w.state_mut().execute("shape.protect", &json!({"ids": [ids[1]], "locks": {"delete": true, "theme_fonts": true}})).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    run_command(&mut w, "window.protection", json!({}));
    save_png(&dir.join("3-two-shapes-that-differ-mixed.png"), paint(&w, &textures));
    let (mut w, textures, _) = look([520.0, 560.0]);
    run_command(&mut w, "window.protection", json!({}));
    save_png(&dir.join("4-narrow-window-one-column.png"), paint(&w, &textures));
}
