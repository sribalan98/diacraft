//! The Line menu's More Lines rows and its thirteen arrow choices, and the Fill & Line tab's folds, number steps, Direction list and Rounding presets.
//! The pointer is
//! given to egui as a person's would be; what is checked is the cells the commands wrote, the undo history and the elements the window drew.

use std::path::{Path, PathBuf};
use std::time::Duration;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{drag_tile_to, edit_window, key, legacy_drop, shape_ids};
use crate::panes::effects_pane::{assert_near, cell, number, steps};
use crate::panes::formatfx::{click_on, shown_in, type_in};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, fast_window_with, move_to, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The thirteen captions of the Arrows menu's first rows, in order.
const PAIRS: [&str; 13] = [
    "No begin, no end",
    "No begin, Open head end",
    "Open head begin, no end",
    "Open head begin, Open head end",
    "No begin, Triangle end",
    "Triangle begin, no end",
    "Triangle begin, Triangle end",
    "No begin, Long triangle end",
    "Long triangle begin, no end",
    "Long triangle begin, Long triangle end",
    "Disc begin, Triangle end",
    "Disc begin, Disc end",
    "Long diamond, hollow begin, Triangle end",
];

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn hit(w: &mut Window, name: &str) {
    click_on(w, name);
}

fn hover(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        move_to(w, at);
    }
    w.rest();
}

fn pane_open(w: &Window) -> bool {
    w.state().window_state()["panes"].to_string().contains("format_shape")
}

fn close_pane(w: &mut Window) {
    run_command(w, "window.pane", json!({"pane": "format_shape", "shown": false}));
    w.rest();
}

fn toggled(w: &Window, label: &str) -> Option<Toggled> {
    w.get_by_label(label).accesskit_node().toggled()
}

/// A rectangle dropped at (4, 5) and selected, the pane shut.
fn window_with_a_rectangle() -> (Window, u32) {
    let mut w = edit_window(WIDE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    (w, id)
}

/// The same with the Format Shape pane open on Fill & Line.
fn window_with_the_pane() -> (Window, u32) {
    let (mut w, id) = window_with_a_rectangle();
    run_command(&mut w, "format.options", json!({}));
    w.rest();
    (w, id)
}

fn open_line_menu(w: &mut Window) {
    hit(w, "ribbon.Home.LineColorGallery");
}

// ---- More Lines ---------------------------------------------------------------------------------------------------------------------------

/// More Lines under Weight and under Dashes open the pane on Fill & Line with the Line section open, and change nothing in the drawing.
#[test]
fn more_lines_opens_the_line_section_and_writes_nothing() {
    let (mut w, _id) = window_with_the_pane();
    hit(&mut w, "pane.format.line.heading");
    assert!(!drawn(&w, "pane.format.line.weight"), "the Line section is folded");
    for through in ["menu.LineWeightGallery", "menu.LinePatternGallery"] {
        close_pane(&mut w);
        assert!(!pane_open(&w));
        let (revision, undo) = (w.state().session().revision(), steps(&w));
        open_line_menu(&mut w);
        hover(&mut w, through);
        hit(&mut w, if through == "menu.LineWeightGallery" { "menu.LineWeightMore" } else { "menu.LineDashesMore" });
        assert!(pane_open(&w), "{through}: the pane is open");
        assert!(drawn(&w, "pane.format.line.weight"), "{through}: the Line section is open");
        assert!(drawn(&w, "pane.format.fill.none"), "{through}: Fill is as it was");
        assert_eq!((w.state().session().revision(), steps(&w)), (revision, undo), "{through}: nothing was written");
        hit(&mut w, "pane.format.line.heading");
        assert!(!drawn(&w, "pane.format.line.weight"));
    }
}

// ---- Arrows -------------------------------------------------------------------------------------------------------------------------------

/// A connector joining two rectangles, with `begin` and `end` arrows set, and the sizes of the end when given.
fn connector(w: &mut Window, from: u32, to: u32, begin: u32, end: u32, end_size: Option<u32>) -> u32 {
    let made = w.state_mut().execute("connector.add", &json!({"from": {"id": from}, "to": {"id": to}})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let mut params = json!({"ids": [id], "begin_arrow": begin, "end_arrow": end});
    if let Some(size) = end_size {
        params["end_arrow_size"] = json!(size);
    }
    run_command(w, "shape.format", params);
    id
}

fn two_rectangles(w: &mut Window) -> (u32, u32) {
    (legacy_drop(w, "rectangle", 3.0, 6.0), legacy_drop(w, "rectangle", 7.0, 6.0))
}

fn marked(w: &Window) -> Vec<&'static str> {
    PAIRS.iter().copied().filter(|caption| toggled(w, caption) == Some(Toggled::True)).collect()
}

/// The third choice sets the begin and the end at once, keeps the end's size, is one undo step, and is the row marked when the menu opens again.
#[test]
fn a_choice_of_the_arrows_menu_sets_both_ends_in_one_undo_step_and_is_marked_after() {
    let mut w = edit_window(WIDE);
    let (a, b) = two_rectangles(&mut w);
    let c = connector(&mut w, a, b, 0, 13, Some(4));
    w.state_mut().select(&[c]);
    w.rest();
    open_line_menu(&mut w);
    hit(&mut w, "menu.LineArrowsGallery");
    for n in 1..=13 {
        assert!(drawn(&w, &format!("menu.ArrowPair{n}")), "row {n}");
    }
    assert_eq!(marked(&w), ["No begin, Long triangle end"], "the row that has the connector's two numbers (0 and 13) is marked, and no other");
    let before = steps(&w);
    hit(&mut w, "menu.ArrowPair3");
    assert_near(number(&mut w, c, "BeginArrow"), 3.0, "BeginArrow");
    assert_near(number(&mut w, c, "EndArrow"), 0.0, "EndArrow");
    assert_near(number(&mut w, c, "EndArrowSize"), 4.0, "EndArrowSize");
    assert_eq!(steps(&w), before + 1, "one undo step, not one for each end");
    open_line_menu(&mut w);
    hit(&mut w, "menu.LineArrowsGallery");
    assert_eq!(marked(&w), ["Open head begin, no end"]);
}

/// Two connectors of which one has both numbers mark no row.
#[test]
fn two_connectors_that_differ_mark_no_arrow_row() {
    let mut w = edit_window(WIDE);
    let (a, b) = two_rectangles(&mut w);
    let first = connector(&mut w, a, b, 3, 0, None);
    let second = connector(&mut w, b, a, 0, 4, None);
    run_command(&mut w, "edit.select", json!({"ids": [first, second]}));
    w.rest();
    open_line_menu(&mut w);
    hit(&mut w, "menu.LineArrowsGallery");
    assert!(marked(&w).is_empty(), "marked: {:?}", marked(&w));
    close_menus(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [first]}));
    w.rest();
    open_line_menu(&mut w);
    hit(&mut w, "menu.LineArrowsGallery");
    assert_eq!(marked(&w), ["Open head begin, no end"], "the one connector that has both numbers");
}

fn close_menus(w: &mut Window) {
    crate::edit::text::editing::key(w, egui::Key::Escape, egui::Modifiers::NONE);
    crate::edit::text::editing::key(w, egui::Key::Escape, egui::Modifiers::NONE);
}

// ---- folds --------------------------------------------------------------------------------------------------------------------------------

/// A heading folds its section alone; Line Options opens the Line section and leaves Fill as it was; a fold lasts while the pane is shut and opened again.
#[test]
fn the_sections_fold_alone_and_an_options_item_opens_only_its_own() {
    let (mut w, _id) = window_with_the_pane();
    assert!(drawn(&w, "pane.format.fill.none") && drawn(&w, "pane.format.line.weight"), "both sections are open at first");
    let (revision, undo) = (w.state().session().revision(), steps(&w));
    hit(&mut w, "pane.format.line.heading");
    assert!(drawn(&w, "pane.format.fill.none") && !drawn(&w, "pane.format.line.weight"), "Line folded, Fill as it was");
    hit(&mut w, "pane.format.fill.heading");
    assert!(!drawn(&w, "pane.format.fill.none") && !drawn(&w, "pane.format.line.weight"), "both folded");
    assert_eq!((w.state().session().revision(), steps(&w)), (revision, undo), "a fold is no command");
    open_line_menu(&mut w);
    hit(&mut w, "menu.LineDialog");
    assert!(drawn(&w, "pane.format.line.weight"), "Line Options opened Line");
    assert!(!drawn(&w, "pane.format.fill.none"), "and left Fill folded");
    close_pane(&mut w);
    run_command(&mut w, "format.options", json!({}));
    w.rest();
    assert!(!drawn(&w, "pane.format.fill.none") && drawn(&w, "pane.format.line.weight"), "the folds last while the pane is shut");
    hit(&mut w, "pane.format.line.heading");
    hit(&mut w, "ribbon.Home.FillColorGallery");
    hit(&mut w, "menu.FillDialog");
    assert!(drawn(&w, "pane.format.fill.none"), "Fill Options opened Fill");
    assert!(!drawn(&w, "pane.format.line.weight"), "and left Line folded");
}

/// `format.options` names the section it opens, and says which ones there are when it is asked for another.
#[test]
fn format_options_takes_a_section_of_the_fill_and_line_tab() {
    let (mut w, _id) = window_with_the_pane();
    hit(&mut w, "pane.format.line.heading");
    run_command(&mut w, "format.options", json!({"section": "Line"}));
    w.rest();
    assert!(drawn(&w, "pane.format.line.weight"));
    let refused = w.state_mut().execute("format.options", &json!({"section": "Nowhere"})).unwrap_err().to_string();
    assert!(refused.contains("no section `Nowhere`") && refused.contains("Fill, Line") && refused.contains("Shadow"), "{refused}");
    let refused = w.state_mut().execute("format.options", &json!({"tab": "Effects", "section": "Line"})).unwrap_err().to_string();
    assert!(refused.contains("Fill & Line tab only"), "{refused}");
}

// ---- order and captions -------------------------------------------------------------------------------------------------------------------

/// The Line section's fields from the top, with the words of their captions.
#[test]
fn the_line_fields_are_in_the_order_and_words_of_the_spec() {
    let (mut w, _id) = window_with_the_pane();
    let order = [
        "pane.format.line.colour",
        "pane.format.line.transparency",
        "pane.format.line.weight",
        "pane.format.line.compound",
        "pane.format.line.dash",
        "pane.format.line.cap",
        "pane.format.line.rounding.presets",
        "pane.format.line.rounding",
        "pane.format.line.begin_arrow",
        "pane.format.line.begin_size",
        "pane.format.line.end_arrow",
        "pane.format.line.end_size",
    ];
    let tops: Vec<f32> = order.iter().map(|name| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.min.y).collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "from the top: {tops:?}");
    for caption in [
        "Compound type",
        "Dash type",
        "Cap type",
        "Rounding presets",
        "Rounding size",
        "Begin Arrow type",
        "Begin Arrow size",
        "End Arrow type",
        "End Arrow size",
    ] {
        assert!(w.query_all_by_label(caption).next().is_some(), "{caption}");
    }
    // Fill folded, so that the Line section is all in view and a box at its foot can be pressed.
    hit(&mut w, "pane.format.fill.heading");
    hit(&mut w, "pane.format.line.begin_size");
    for size in ["Very Small", "Small", "Medium", "Large", "Extra Large", "Jumbo", "Colossal"] {
        assert!(w.query_all_by_label(size).next().is_some(), "{size}");
    }
}

// ---- steps --------------------------------------------------------------------------------------------------------------------------------

/// Plus makes 1%, minus goes back and greys at 0, each press is one undo step, and 99.5 plus is 100.
#[test]
fn the_transparency_buttons_step_by_one_percent_and_stop_at_both_ends() {
    let (mut w, id) = window_with_the_pane();
    assert_eq!(shown_in(&w, "pane.format.line.transparency"), "0%");
    assert!(!enabled(&w, "pane.format.line.transparency.down"), "nothing below 0");
    let before = steps(&w);
    hit(&mut w, "pane.format.line.transparency.up");
    assert_near(number(&mut w, id, "LineColorTrans"), 0.01, "LineColorTrans");
    assert_eq!(shown_in(&w, "pane.format.line.transparency"), "1%");
    assert_eq!(steps(&w), before + 1);
    hit(&mut w, "pane.format.line.transparency.down");
    assert_near(number(&mut w, id, "LineColorTrans"), 0.0, "LineColorTrans");
    assert!(!enabled(&w, "pane.format.line.transparency.down"), "the minus button is grey at 0");
    for _ in 0..3 {
        hit(&mut w, "pane.format.line.transparency.up");
    }
    assert_eq!(steps(&w), before + 5, "five presses, five undo steps");
    assert_near(number(&mut w, id, "LineColorTrans"), 0.03, "LineColorTrans");
    run_command(&mut w, "shape.format", json!({"ids": [id], "line_transparency": 99.5}));
    w.rest();
    hit(&mut w, "pane.format.line.transparency.up");
    assert_near(number(&mut w, id, "LineColorTrans"), 1.0, "LineColorTrans, not 1.005");
    assert_eq!(shown_in(&w, "pane.format.line.transparency"), "100%");
    assert!(!enabled(&w, "pane.format.line.transparency.up"), "nothing above 100");
}

/// The fill's transparency, and the position and the transparency of a gradient stop, step the same way.
#[test]
fn the_fill_and_the_gradient_stop_have_the_same_buttons() {
    let (mut w, id) = window_with_the_pane();
    hit(&mut w, "pane.format.fill.transparency.up");
    assert_near(number(&mut w, id, "FillForegndTrans"), 0.01, "FillForegndTrans");
    run_command(&mut w, "format.gradient", json!({"kind": "linear", "angle": 0}));
    w.rest();
    let before = steps(&w);
    hit(&mut w, "pane.format.fill.gradient.stop.transparency.up");
    assert_eq!(shown_in(&w, "pane.format.fill.gradient.stop.transparency"), "1%");
    hit(&mut w, "pane.format.fill.gradient.stop.position.up");
    assert_eq!(shown_in(&w, "pane.format.fill.gradient.stop.position"), "1%");
    assert_eq!(steps(&w), before + 2, "one undo step each");
    assert!(cell(&mut w, id, "FillGradientEnabled")["value"].as_f64().unwrap_or(0.0) > 0.0);
}

// ---- direction ----------------------------------------------------------------------------------------------------------------------------

/// The third-from-last choice of Direction sets the angle, the list follows an angle that is typed, and another angle shows Custom.
#[test]
fn direction_sets_the_angle_of_a_linear_gradient_and_shows_custom_for_another() {
    let (mut w, id) = window_with_the_pane();
    run_command(&mut w, "format.gradient", json!({"kind": "linear", "angle": 0}));
    w.rest();
    assert_eq!(shown_in(&w, "pane.format.fill.gradient.direction"), "To the right");
    let before = steps(&w);
    hit(&mut w, "pane.format.fill.gradient.direction");
    hit(&mut w, "pane.format.fill.gradient.direction.3");
    assert_eq!(shown_in(&w, "pane.format.fill.gradient.direction"), "To the bottom left");
    assert_near(number(&mut w, id, "FillGradientDir"), 0.0, "FillGradientDir");
    // The cell holds 2.35619449 radians (the spec's number); `sheet.cell` answers it in the degrees the cell's unit says.
    assert_near(number(&mut w, id, "FillGradientAngle"), 135.0, "FillGradientAngle in degrees");
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert_eq!(shown_in(&w, "pane.format.fill.gradient.angle"), "135\u{b0}");
    type_in(&mut w, "pane.format.fill.gradient.angle", "100");
    assert_eq!(shown_in(&w, "pane.format.fill.gradient.direction"), "Custom");
}

// ---- rounding presets ---------------------------------------------------------------------------------------------------------------------

/// A preset is a length on paper. On a page at 1/4 in to 1 ft the 1/8 in preset is 6 in in the drawing; on a metric page 2 mm is 0.078740 in.
#[test]
fn a_rounding_preset_is_a_length_on_paper() {
    let (mut w, id) = window_with_a_rectangle();
    run_command(&mut w, "page.scale", json!({"preset": "arch_1_4"}));
    run_command(&mut w, "format.options", json!({}));
    w.rest();
    assert_eq!(shown_in(&w, "pane.format.line.rounding.presets"), "None");
    hit(&mut w, "pane.format.line.rounding.presets");
    hit(&mut w, "pane.format.line.rounding.presets.2");
    assert_near(number(&mut w, id, "Rounding"), 6.0, "Rounding in the drawing: 1/8 in on paper at 48 to 1");
    assert_eq!(shown_in(&w, "pane.format.line.rounding.presets"), "1/8 in");
    run_command(&mut w, "file.new", json!({"units": "metric"}));
    w.rest();
    let id = legacy_drop(&mut w, "rectangle", 5.0, 5.0);
    w.state_mut().select(&[id]);
    run_command(&mut w, "format.options", json!({}));
    w.rest();
    hit(&mut w, "pane.format.line.rounding.presets");
    assert!(w.query_by_label("10 mm").is_some() && w.query_by_label("1/8 in").is_none(), "millimetres on a metric page");
    hit(&mut w, "pane.format.line.rounding.presets.2");
    assert_near(number(&mut w, id, "Rounding"), 0.078740, "2 mm on paper, in inches");
    assert_eq!(shown_in(&w, "pane.format.line.rounding.presets"), "2 mm");
}

// ---- pictures -----------------------------------------------------------------------------------------------------------------------------

/// A window on a new drawing at 100% zoom with a rectangle selected, and a renderer that keeps the textures, so that a frame can be written out.
fn picture_window(size: [f32; 2]) -> (Window, Textures) {
    let textures = Textures::default();
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = fast_window_with(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), size, textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let id = legacy_drop(&mut w, "rectangle", 4.0, 5.0);
    w.state_mut().select(&[id]);
    w.rest();
    (w, textures)
}

/// The window's frame as `<name>.png` in `dir`.
fn shoot(dir: &Path, w: &mut Window, textures: &Textures, name: &str) {
    w.advance(Duration::from_secs(1));
    w.rest();
    save_png(&dir.join(format!("{name}.png")), paint(w, textures));
}

/// Writes pictures of the Line menu's lists and of the Fill & Line tab, wide and narrow, into the folder `FILLLINE_FRAMES` names, for a person to look at. Nothing is asserted on them.
#[test]
#[ignore = "writes pictures of the line menus and the fill and line tab to FILLLINE_FRAMES, for a person to look at"]
fn pictures_of_the_line_menus_and_the_fill_and_line_tab() {
    let dir = PathBuf::from(std::env::var_os("FILLLINE_FRAMES").expect("FILLLINE_FRAMES names the folder to write to"));
    for (size, tag) in [(WIDE, "wide"), ([800.0, 900.0], "narrow")] {
        let (mut w, textures) = picture_window(size);
        open_line_menu(&mut w);
        hover(&mut w, "menu.LineWeightGallery");
        shoot(&dir, &mut w, &textures, &format!("{tag}_weight_menu"));
        hover(&mut w, "menu.LinePatternGallery");
        shoot(&dir, &mut w, &textures, &format!("{tag}_dashes_menu"));
        hover(&mut w, "menu.LineArrowsGallery");
        shoot(&dir, &mut w, &textures, &format!("{tag}_arrows_menu"));
        let (mut w, textures) = picture_window(size);
        run_command(&mut w, "format.options", json!({}));
        w.rest();
        shoot(&dir, &mut w, &textures, &format!("{tag}_pane"));
        hit(&mut w, "pane.format.line.rounding.presets");
        shoot(&dir, &mut w, &textures, &format!("{tag}_rounding_presets"));
        key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
        run_command(&mut w, "format.gradient", json!({"kind": "linear", "angle": 135}));
        w.rest();
        shoot(&dir, &mut w, &textures, &format!("{tag}_gradient"));
        hit(&mut w, "pane.format.fill.gradient.direction");
        shoot(&dir, &mut w, &textures, &format!("{tag}_direction_list"));
        key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
        hit(&mut w, "pane.format.fill.heading");
        shoot(&dir, &mut w, &textures, &format!("{tag}_fill_folded"));
        hit(&mut w, "pane.format.line.heading");
        shoot(&dir, &mut w, &textures, &format!("{tag}_both_folded"));
    }
}
