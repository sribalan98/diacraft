//! The Ruler & Grid dialog that View > Show's launcher opens. It opens with
//! the page's cells, per axis: Subdivisions and Ruler zero for the rulers, Grid spacing, Minimum spacing and Grid origin for the grid. OK writes what was changed
//! in one undo step (`page.ruler_grid`), Cancel and Escape change nothing, a value out of range is refused in words with the dialog left open, and the grid and the
//! rulers are drawn again from the cells. The pointer and the keys are given to egui as a person's would be.
//!
//! The drawing is the fixed test page (`Document::new_blank`: US Letter landscape whose `DrawingScale` holds `IN`), so every length here is in inches unless a test
//! gives the page another unit.

use diacraft_ui_egui::canvas::grid::ruler_tick;
use diacraft_ui_egui::canvas::page_drawing::page_settings;
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, elements_named, press, run_command};

const FIELDS: [&str; 5] = ["grid", "min_spacing", "grid_origin", "subdivisions", "ruler_zero"];

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned))
}

fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// Opens the list `combo` and takes the row `item` of it.
fn choose(w: &mut Window, combo: &str, item: &str) {
    press(w, combo);
    w.rest();
    assert!(w.state().element(item).is_some(), "{item} is not in the open list: {:?}", elements_named(w, &format!("{combo}.")));
    press(w, item);
    w.rest();
}

/// Types `text` into the box `name`, over what it held.
fn type_into(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// What the page's cells say, through the engine (`page.ruler_grid_settings`).
fn settings(w: &mut Window) -> Value {
    w.state_mut().execute("page.ruler_grid_settings", &json!({})).unwrap()
}

/// The dialog as the window state has it (`null` while it is closed).
fn dialog(w: &Window) -> Value {
    w.state().window_state()["rulerGrid"].clone()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

/// A window on the test page at 100%, on the View tab.
fn view_window() -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    w
}

/// Opens the dialog the way a person does: the Show group's launcher.
fn open(w: &mut Window) {
    press(w, "ribbon.View.RulerAndGridDialog");
    w.rest();
    assert!(!dialog(w).is_null(), "the launcher opened no dialog: {:?}", w.state().window_state()["rulerGrid"]);
}

#[test]
fn the_launcher_opens_the_dialog_with_the_pages_values() {
    let mut w = view_window();
    let cell = |name: &str, formula: &str| json!({"page": 1, "cell": name, "formula": formula});
    run_command(
        &mut w,
        "sheet.set_cells",
        json!({"writes": [cell("XGridDensity", "4"), cell("YRulerDensity", "8"), cell("XRulerOrigin", "1.5 in"), cell("YGridSpacing", "0.25 in")]}),
    );
    assert!(w.state().element("ribbon.View.RulerAndGridDialog").is_some_and(|e| e.enabled), "the launcher works on a drawing");
    open(&mut w);
    assert!(w.state().is_modal_open(), "the dialog is modal");
    let d = dialog(&w);
    assert_eq!(d["x"]["grid"], "normal", "{d}");
    assert_eq!(d["y"]["grid"], "fine", "{d}");
    assert_eq!(d["x"]["subdivisions"], "fine", "{d}");
    assert_eq!(d["y"]["subdivisions"], "coarse", "{d}");
    assert_eq!(d["x"]["ruler_zero"], "1.5 in", "{d}");
    assert_eq!(d["y"]["min_spacing"], "0.25 in", "{d}");
    assert_eq!(d["x"]["min_spacing"], "0 in", "{d}");
    assert_eq!(d["y"]["grid_origin"], "0 in", "{d}");
    for axis in ["x", "y"] {
        for field in FIELDS {
            let name = format!("rulergrid.{field}.{axis}");
            assert!(w.state().element(&name).is_some_and(|e| e.enabled), "{name} is drawn and works");
        }
    }
    for name in ["rulergrid.ok", "rulergrid.cancel"] {
        assert!(w.state().element(name).is_some(), "{name}");
    }
}

/// The brief's vector: Fixed with 0.5 in on the horizontal grid writes `XGridDensity` and `XGridSpacing` in one undo step, and the grid is drawn again from them.
#[test]
fn a_fixed_horizontal_grid_of_half_an_inch_is_one_undo_step_and_the_grid_redraws() {
    let mut w = view_window();
    let before = w.state().canvas_report().grid;
    assert!(before[0].is_some_and(|g| !g.fixed), "a new page's grid is variable: {before:?}");
    open(&mut w);
    choose(&mut w, "rulergrid.grid.x", "rulergrid.grid.x.fixed");
    type_into(&mut w, "rulergrid.min_spacing.x", "0.5 in");
    let (steps, revision) = (undo_steps(&w), w.state().session().revision());
    assert_eq!(w.state().session().revision(), revision, "nothing is written before OK");
    click_on(&mut w, "rulergrid.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(undo_label(&w).as_deref(), Some("Ruler & Grid"));
    let s = settings(&mut w);
    assert_eq!(s["x"]["grid"], "fixed", "{s}");
    assert!(near(s["x"]["min_spacing"].as_f64().unwrap(), 0.5), "{s}");
    assert_eq!(s["y"]["grid"], "fine", "the vertical grid is left alone: {s}");
    let grid = w.state().canvas_report().grid;
    let x = grid[0].expect("a horizontal grid is drawn");
    assert!(x.fixed && near(x.lines.pitch, 0.5), "the grid is drawn again at 0.5 in: {x:?}");
    assert!(grid[1].is_some_and(|g| !g.fixed), "{grid:?}");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(w.state().canvas_report().grid[0].is_some_and(|g| !g.fixed), "undo takes the fixed grid back");
}

#[test]
fn cancel_and_escape_change_nothing() {
    let mut w = view_window();
    let (steps, revision) = (undo_steps(&w), w.state().session().revision());
    open(&mut w);
    choose(&mut w, "rulergrid.grid.x", "rulergrid.grid.x.fixed");
    type_into(&mut w, "rulergrid.min_spacing.x", "0.5");
    click_on(&mut w, "rulergrid.cancel");
    assert!(dialog(&w).is_null(), "Cancel closes the dialog");
    assert_eq!((undo_steps(&w), w.state().session().revision()), (steps, revision), "Cancel writes nothing");
    // The draft is gone: the dialog opens again with the page's values.
    open(&mut w);
    assert_eq!(dialog(&w)["x"]["grid"], "fine");
    assert_eq!(dialog(&w)["x"]["min_spacing"], "0 in");
    choose(&mut w, "rulergrid.subdivisions.y", "rulergrid.subdivisions.y.coarse");
    type_into(&mut w, "rulergrid.ruler_zero.x", "2");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "Escape closes the dialog");
    assert_eq!((undo_steps(&w), w.state().session().revision()), (steps, revision), "Escape writes nothing");
    let s = settings(&mut w);
    assert_eq!(s["y"]["subdivisions"], "fine", "{s}");
    // The window command closes it too, and sends nothing.
    open(&mut w);
    run_command(&mut w, "window.rulerGrid", json!({"close": true}));
    assert!(dialog(&w).is_null());
    assert_eq!(w.state().session().revision(), revision);
}

#[test]
fn an_out_of_range_value_is_refused_in_words_and_the_dialog_stays_open() {
    let mut w = view_window();
    let revision = w.state().session().revision();
    open(&mut w);
    type_into(&mut w, "rulergrid.min_spacing.x", "-0.5");
    click_on(&mut w, "rulergrid.ok");
    let d = dialog(&w);
    assert!(!d.is_null(), "the dialog stays open");
    let said = d["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("Minimum spacing") && said.contains("Horizontal") && said.contains("0 or more"), "{said}");
    assert!(w.state().element("rulergrid.error").is_some(), "the words are on the screen");
    assert_eq!(w.state().session().revision(), revision, "nothing is written");
    // A text that is no length is refused in words too.
    type_into(&mut w, "rulergrid.min_spacing.x", "abc");
    click_on(&mut w, "rulergrid.ok");
    let said = dialog(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("Minimum spacing (Horizontal)") && said.contains("abc"), "{said}");
    // A fixed grid needs a spacing more than 0.
    type_into(&mut w, "rulergrid.min_spacing.x", "0");
    choose(&mut w, "rulergrid.grid.y", "rulergrid.grid.y.fixed");
    click_on(&mut w, "rulergrid.ok");
    let said = dialog(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("Minimum spacing") && said.contains("Vertical") && said.contains("more than 0 for a fixed grid"), "{said}");
    assert_eq!(w.state().session().revision(), revision, "still nothing is written");
    // Put right, OK writes and closes.
    type_into(&mut w, "rulergrid.min_spacing.y", "0.25");
    click_on(&mut w, "rulergrid.ok");
    assert!(dialog(&w).is_null(), "{:?}", dialog(&w));
    let s = settings(&mut w);
    assert_eq!(s["y"]["grid"], "fixed", "{s}");
    assert!(near(s["y"]["min_spacing"].as_f64().unwrap(), 0.25), "{s}");
}

/// Escape with a list open closes the list and leaves the dialog open; a second Escape closes the dialog.
#[test]
fn escape_closes_an_open_list_before_the_dialog() {
    let mut w = view_window();
    open(&mut w);
    press(&mut w, "rulergrid.grid.x");
    w.rest();
    assert!(w.state().element("rulergrid.grid.x.fixed").is_some(), "the list is open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("rulergrid.grid.x.fixed").is_none(), "Escape closed the list");
    assert!(!dialog(&w).is_null(), "and left the dialog open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "a second Escape closes the dialog");
}

/// A dialog that changed nothing writes nothing: OK closes it, with no undo step and the drawing as it was.
#[test]
fn ok_with_nothing_changed_writes_nothing() {
    let mut w = view_window();
    let (steps, revision) = (undo_steps(&w), w.state().session().revision());
    open(&mut w);
    // A choice taken and given back is no change.
    choose(&mut w, "rulergrid.grid.y", "rulergrid.grid.y.coarse");
    choose(&mut w, "rulergrid.grid.y", "rulergrid.grid.y.fine");
    click_on(&mut w, "rulergrid.ok");
    assert!(dialog(&w).is_null());
    assert_eq!((undo_steps(&w), w.state().session().revision()), (steps, revision));
}

/// The rulers are drawn from the cells too: Coarse subdivisions put the top ruler's ticks further apart, and the zero moves where the ruler reads 0.
#[test]
fn the_rulers_follow_the_subdivisions_and_the_zero() {
    let mut w = view_window();
    let ppi = w.state().window_state()["pointsPerInch"].as_f64().unwrap();
    let tick = |w: &Window| ruler_tick(&page_settings(w.state().session().document().unwrap(), 1).unwrap(), ppi, true).unwrap();
    let fine = tick(&w);
    open(&mut w);
    choose(&mut w, "rulergrid.subdivisions.x", "rulergrid.subdivisions.x.coarse");
    type_into(&mut w, "rulergrid.ruler_zero.x", "2 in");
    type_into(&mut w, "rulergrid.grid_origin.y", "-0.75");
    click_on(&mut w, "rulergrid.ok");
    assert!(dialog(&w).is_null());
    let coarse = tick(&w);
    assert!(coarse > fine * 1.5, "Coarse ticks are further apart: {fine} then {coarse}");
    let read = page_settings(w.state().session().document().unwrap(), 1).unwrap();
    assert!(near(read.ruler_origin.0, 2.0) && near(read.grid_origin.1, -0.75), "{read:?}");
    assert!(w.state().canvas_report().rulers);
}

/// On a millimetre page the dialog shows millimetres, and a number typed with no unit is in them.
#[test]
fn a_metric_page_shows_and_takes_millimetres() {
    let mut w = view_window();
    run_command(&mut w, "page.scale", json!({"paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
    open(&mut w);
    assert_eq!(dialog(&w)["x"]["min_spacing"], "0 mm");
    choose(&mut w, "rulergrid.grid.x", "rulergrid.grid.x.fixed");
    type_into(&mut w, "rulergrid.min_spacing.x", "5");
    click_on(&mut w, "rulergrid.ok");
    assert!(dialog(&w).is_null(), "{:?}", dialog(&w));
    let s = settings(&mut w);
    assert!(near(s["x"]["min_spacing"].as_f64().unwrap(), 5.0 / 25.4), "{s}");
    open(&mut w);
    assert_eq!(dialog(&w)["x"]["min_spacing"], "5 mm");
}

/// Programmatic calls never open the dialog: the page command writes the cells, and only the window's command shows it.
#[test]
fn the_page_command_never_opens_the_dialog() {
    let mut w = view_window();
    run_command(&mut w, "page.ruler_grid", json!({"grid_x": "coarse"}));
    assert!(dialog(&w).is_null());
    assert_eq!(settings(&mut w)["x"]["grid"], "coarse");
    run_command(&mut w, "window.rulerGrid", json!({}));
    assert_eq!(dialog(&w)["x"]["grid"], "coarse");
}

/// Pictures of the dialog as DiaCraft draws it, written to the folder `RULER_GRID_DUMP` names, for a person to look at: at 100% and 125% in each theme, with the
/// dialog open over the page, with a refusal, and the page after a fixed horizontal grid of half an inch. Not a test of anything.
#[test]
#[ignore = "writes pictures of the dialog to RULER_GRID_DUMP, for a person to look at"]
fn a_look_at_the_dialog() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    use diacraft_ui_egui::DiacraftApp;
    use diacraft_ui_egui::render_worker::bundled_drawer;

    let dir = std::path::PathBuf::from(std::env::var_os("RULER_GRID_DUMP").expect("RULER_GRID_DUMP names the folder to write to"));
    for (ppp, scale) in [(1.0_f32, "100"), (1.25, "125")] {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
            let mut w = egui_kittest::Harness::builder()
                .with_size([1200.0, 800.0])
                .with_pixels_per_point(ppp)
                .with_step_dt(1.0 / 60.0)
                .renderer(textures.clone())
                .build_eframe(|_| {
                    app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
                });
            w.rest();
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            run_command(&mut w, "view.zoom", json!({"percent": 100}));
            run_command(&mut w, "window.tab", json!({"tab": "View"}));
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{scale}-{theme}-{name}.png")), paint(w, &textures));
            open(&mut w);
            shot(&w, "open");
            press(&mut w, "rulergrid.grid.x");
            w.rest();
            shot(&w, "grid-list");
            key(&mut w, Key::Escape, Modifiers::NONE);
            type_into(&mut w, "rulergrid.min_spacing.x", "-1");
            click_on(&mut w, "rulergrid.ok");
            shot(&w, "refused");
            choose(&mut w, "rulergrid.grid.x", "rulergrid.grid.x.fixed");
            type_into(&mut w, "rulergrid.min_spacing.x", "0.5 in");
            choose(&mut w, "rulergrid.subdivisions.x", "rulergrid.subdivisions.x.coarse");
            type_into(&mut w, "rulergrid.ruler_zero.x", "2 in");
            shot(&w, "filled");
            click_on(&mut w, "rulergrid.ok");
            shot(&w, "after");
            // A narrow window: the columns narrow and nothing is cut off.
            w.set_size(egui::vec2(420.0, 700.0));
            w.rest();
            // The ribbon folds the Show group away at this width: the window command opens the dialog.
            run_command(&mut w, "window.rulerGrid", json!({}));
            shot(&w, "narrow");
            assert!(w.state().element("rulergrid.ruler_zero.y").is_some_and(|e| e.rect.right() <= 420.0), "the vertical column is in the window");
        }
    }
}
