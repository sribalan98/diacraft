//! The Page Size tab and the buttons of Page Setup: Apply, the size boxes that show
//! the choice and take a length in the page's unit, the orientation buttons, the size a family opens on,
//! the Drawing Scale tab's real-size boxes, and the label of the page-edge drag.
//!
//! A test reads what the window reports (`pageSetupSize`, `pageSetupScale`, `pageResize`, `ui.elements`, the accessible names) and the page the dialog left.

use egui::{Event, Key, Modifiers, PointerButton, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::dialogs::page_setup::page_setup_rest::{
    choose_family, choose_size, drawing_in, is_enabled, ok, open_tab, page_inches, rect_of, setup, shown, size_tab, tab_scale, type_into, within,
};
use crate::edit::text::editing::{edit_window, key};
use crate::support::{Rest, Window, input, move_to, press, run_command};

/// The page on view in millimetres.
fn page_mm(w: &mut Window) -> (f64, f64) {
    let (width, height) = page_inches(w);
    (width * 25.4, height * 25.4)
}

/// Whether the page is `width` by `height` millimetres, to a thousandth.
fn is_mm(w: &mut Window, width: f64, height: f64) -> bool {
    let (now_w, now_h) = page_mm(w);
    (now_w - width).abs() < 1.0e-3 && (now_h - height).abs() < 1.0e-3
}

/// One Undo.
fn undo(w: &mut Window) {
    run_command(w, "edit.undo", json!({}));
    w.rest();
}

/// The steps Undo could take back.
fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn escape(w: &mut Window) {
    key(w, Key::Escape, Modifiers::NONE);
    w.rest();
}

fn choose_option(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

fn dialog_tab(w: &Window) -> Value {
    w.state().window_state()["pageSetup"].clone()
}

/// The check the Page Size work starts from: on an A4 drawing a custom page of 250 by 140 is 250 by 140 millimetres, and OK with nothing changed leaves
/// the page as it was.
#[test]
fn on_an_a4_drawing_a_custom_page_of_250_by_140_is_250_by_140_millimetres_and_ok_with_no_change_keeps_the_page() {
    let mut w = drawing_in("metric");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    let before = setup(&mut w);
    let revision = w.state().session().revision();
    open_tab(&mut w, "Page Size");
    ok(&mut w);
    assert_eq!(setup(&mut w), before, "OK with nothing changed leaves the page as it was");
    assert_eq!(w.state().session().revision(), revision, "and sends nothing");
    open_tab(&mut w, "Page Size");
    choose_option(&mut w, "pagesetup.size.custom");
    type_into(&mut w, "pagesetup.size.width", "250");
    type_into(&mut w, "pagesetup.size.height", "140");
    ok(&mut w);
    assert!(is_mm(&mut w, 250.0, 140.0), "{:?}", page_mm(&mut w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Apply stands between OK and Cancel and is greyed while the draft would send nothing.
#[test]
fn apply_stands_between_ok_and_cancel_and_is_greyed_until_the_draft_changes() {
    let mut w = drawing_in("metric");
    open_tab(&mut w, "Page Size");
    let (ok_button, apply, cancel) = (rect_of(&w, "pagesetup.ok"), rect_of(&w, "pagesetup.apply"), rect_of(&w, "pagesetup.cancel"));
    assert!(ok_button.right() <= apply.left() && apply.right() <= cancel.left(), "OK, Apply, Cancel: {ok_button:?} {apply:?} {cancel:?}");
    assert!(!is_enabled(&w, "pagesetup.apply"), "nothing is changed");
    choose_option(&mut w, "pagesetup.size.predefined");
    assert!(is_enabled(&w, "pagesetup.apply"), "Pre-defined size turns Auto Size off: a change");
    choose_option(&mut w, "pagesetup.size.auto");
    assert!(!is_enabled(&w, "pagesetup.apply"), "back to what the page has: nothing to send");
    // The other tabs count: a name typed on Page Properties.
    open_tab(&mut w, "Page Properties");
    type_into(&mut w, "pagesetup.name", "Plan");
    assert!(is_enabled(&w, "pagesetup.apply"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pre-defined size and Landscape on an A4 drawing, Apply: the page is 297 by 210 mm, the dialog stays open with Apply greyed, and it is one undo step. Escape
/// keeps the page, and one Undo gives the page back as it was.
#[test]
fn apply_commits_the_draft_in_one_undo_step_and_the_dialog_stays_open() {
    let mut w = drawing_in("metric");
    let before = setup(&mut w);
    open_tab(&mut w, "Page Size");
    choose_option(&mut w, "pagesetup.size.predefined");
    choose_option(&mut w, "pagesetup.orientation.landscape");
    let steps = undo_steps(&w);
    press(&mut w, "pagesetup.apply");
    w.rest();
    assert_eq!(dialog_tab(&w), "Page Size", "the dialog stays open");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    assert!(is_mm(&mut w, 297.0, 210.0), "{:?}", page_mm(&mut w));
    assert!(!is_enabled(&w, "pagesetup.apply"), "the page is the new starting point: nothing is left to send");
    assert_eq!(size_tab(&w)["choice"], "predefined");
    assert_eq!(size_tab(&w)["orientation"], "landscape");
    escape(&mut w);
    assert!(dialog_tab(&w).is_null(), "Escape closes the dialog");
    assert!(is_mm(&mut w, 297.0, 210.0), "and keeps what was applied");
    undo(&mut w);
    assert_eq!(setup(&mut w), before, "one Undo takes it back");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Apply and then OK with no further change are one undo step, not two.
#[test]
fn apply_and_then_ok_with_no_further_change_is_one_undo_step() {
    let mut w = drawing_in("metric");
    let before = setup(&mut w);
    open_tab(&mut w, "Page Size");
    choose_option(&mut w, "pagesetup.size.predefined");
    choose_option(&mut w, "pagesetup.orientation.landscape");
    press(&mut w, "pagesetup.apply");
    w.rest();
    let steps = undo_steps(&w);
    ok(&mut w);
    assert_eq!(undo_steps(&w), steps, "OK sends nothing after Apply");
    undo(&mut w);
    assert_eq!(setup(&mut w), before, "one Undo takes both back");
}

/// Apply goes on for a second change, from the page the first left.
#[test]
fn apply_twice_makes_two_steps_and_each_one_undoes_alone() {
    let mut w = drawing_in("metric");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    let before = setup(&mut w);
    open_tab(&mut w, "Page Size");
    choose_option(&mut w, "pagesetup.orientation.landscape");
    press(&mut w, "pagesetup.apply");
    w.rest();
    let landscape = setup(&mut w);
    choose_family(&mut w, "standard");
    assert!(is_enabled(&w, "pagesetup.apply"), "a size of another family is a change");
    press(&mut w, "pagesetup.apply");
    w.rest();
    assert_eq!(setup(&mut w)["size"]["id"], "letter");
    assert_eq!(setup(&mut w)["orientation"], "landscape", "the page stays on its side");
    undo(&mut w);
    assert_eq!(setup(&mut w), landscape);
    undo(&mut w);
    assert_eq!(setup(&mut w), before);
}

/// A draft that cannot be sent gives OK's refusal on Apply, and nothing changes.
#[test]
fn apply_with_a_draft_that_cannot_be_sent_says_why_and_changes_nothing() {
    let mut w = drawing_in("metric");
    open_tab(&mut w, "Page Size");
    choose_option(&mut w, "pagesetup.size.custom");
    type_into(&mut w, "pagesetup.size.width", "abc");
    assert!(is_enabled(&w, "pagesetup.apply"), "the draft is not what the page has");
    let (before, revision) = (setup(&mut w), w.state().session().revision());
    press(&mut w, "pagesetup.apply");
    w.rest();
    assert_eq!(dialog_tab(&w), "Page Size", "the dialog stays");
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(setup(&mut w), before);
    w.get_by_label_contains("numbers above 0 in millimeters");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A page not made yet has nothing to apply to: Apply stays greyed whatever is typed.
#[test]
fn apply_stays_greyed_for_a_page_that_is_not_made_yet() {
    let mut w = drawing_in("metric");
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Properties", "new": "background"}));
    w.rest();
    assert!(!is_enabled(&w, "pagesetup.apply"));
    type_into(&mut w, "pagesetup.name", "Back");
    assert!(!is_enabled(&w, "pagesetup.apply"), "still greyed after a change");
    assert!(is_enabled(&w, "pagesetup.ok"));
}

/// While the page expands as needed the two boxes show its size with the unit, greyed, and so do the orientation buttons; Custom size makes the boxes live.
#[test]
fn the_size_boxes_are_greyed_until_custom_size_and_show_the_page_with_its_unit() {
    let mut w = drawing_in("metric");
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["choice"], "auto");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "210 mm", "height": "297 mm"}));
    assert_eq!(shown(&w, "pagesetup.size.width"), "210 mm");
    assert_eq!(shown(&w, "pagesetup.size.height"), "297 mm");
    for name in ["pagesetup.size.width", "pagesetup.size.height", "pagesetup.orientation.portrait", "pagesetup.orientation.landscape"] {
        assert!(!is_enabled(&w, name), "{name} is greyed while the page expands as needed");
    }
    choose_option(&mut w, "pagesetup.size.predefined");
    assert!(!is_enabled(&w, "pagesetup.size.width") && !is_enabled(&w, "pagesetup.size.height"), "a listed size shows its size in greyed boxes");
    assert!(is_enabled(&w, "pagesetup.orientation.portrait") && is_enabled(&w, "pagesetup.orientation.landscape"), "and the orientation is live");
    choose_option(&mut w, "pagesetup.size.custom");
    assert!(is_enabled(&w, "pagesetup.size.width") && is_enabled(&w, "pagesetup.size.height"));
    assert!(is_enabled(&w, "pagesetup.orientation.portrait"));
    // A drawing in inches shows the unit it counts in.
    let mut w = drawing_in("us");
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "8.5 in", "height": "11 in"}));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Custom size on an A4 drawing: 250 and 140 typed make Landscape the choice before OK; OK gives a page of 250 by 140 mm (not 6,350 by 3,556), and the printer
/// paper stays upright. A length typed with its unit is taken as it is: 5 in is 127 mm.
#[test]
fn a_custom_size_typed_alone_is_millimetres_and_a_wide_one_chooses_landscape_at_once() {
    let mut w = drawing_in("metric");
    open_tab(&mut w, "Page Size");
    choose_option(&mut w, "pagesetup.size.custom");
    type_into(&mut w, "pagesetup.size.width", "250");
    type_into(&mut w, "pagesetup.size.height", "140");
    assert_eq!(size_tab(&w)["orientation"], "landscape", "a width above the height is Landscape at once");
    assert_eq!(w.get_by_label("Landscape").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    ok(&mut w);
    assert!(is_mm(&mut w, 250.0, 140.0), "{:?}", page_mm(&mut w));
    let (width, height) = page_inches(&mut w);
    assert!((width - 9.842_520).abs() < 1.0e-5, "9.842520 in: {width}");
    assert!((height - 5.511_811).abs() < 1.0e-5, "5.511811 in: {height}");
    let now = setup(&mut w);
    assert_eq!(now["orientation"], "landscape");
    assert_eq!(now["paper"]["orientation"], "portrait", "the printer paper is left as it was");
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["choice"], "custom");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "250 mm", "height": "140 mm"}));
    type_into(&mut w, "pagesetup.size.width", "5 in");
    type_into(&mut w, "pagesetup.size.height", "300");
    assert_eq!(size_tab(&w)["orientation"], "portrait", "a height above the width is Portrait");
    ok(&mut w);
    assert!(is_mm(&mut w, 127.0, 300.0), "5 in is 127 mm and a plain 300 is millimetres: {:?}", page_mm(&mut w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The orientation buttons are greyed while the page expands as needed, under Same as printer paper size and under Size to fit drawing contents, where the paper or the
/// shapes decide, and live under a listed size and a custom size. A greyed pair shows the way the choice gives the page.
#[test]
fn the_orientation_buttons_are_greyed_where_the_paper_or_the_shapes_decide() {
    let mut w = drawing_in("metric");
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    open_tab(&mut w, "Print Setup");
    choose_option(&mut w, "pagesetup.paper_orientation.landscape");
    open_tab(&mut w, "Page Size");
    let both = |w: &Window| (is_enabled(w, "pagesetup.orientation.portrait"), is_enabled(w, "pagesetup.orientation.landscape"));
    for (option, live) in [
        ("pagesetup.size.auto", false),
        ("pagesetup.size.predefined", true),
        ("pagesetup.size.custom", true),
        ("pagesetup.size.same_as_paper", false),
        ("pagesetup.size.fit", false),
    ] {
        choose_option(&mut w, option);
        assert_eq!(both(&w), (live, live), "{option}");
    }
    // Under Same as printer paper size the paper is landscape: the greyed pair says so, and the boxes show the sheet.
    choose_option(&mut w, "pagesetup.size.same_as_paper");
    assert_eq!(w.get_by_label("Landscape").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    assert_eq!(size_tab(&w)["custom"], json!({"width": "297 mm", "height": "210 mm"}), "the boxes show the sheet");
    assert!(!is_enabled(&w, "pagesetup.size.width"));
    // A page that is on its side under Auto stays so after OK: the orientation buttons greyed send nothing.
    let before = setup(&mut w);
    choose_option(&mut w, "pagesetup.size.predefined");
    choose_option(&mut w, "pagesetup.orientation.landscape");
    choose_option(&mut w, "pagesetup.size.auto");
    ok(&mut w);
    assert_eq!(setup(&mut w)["orientation"], before["orientation"], "no orientation was sent under Auto Size");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A listed size's boxes follow the family and the orientation, and Custom size starts from what they show.
#[test]
fn the_boxes_show_the_listed_size_and_custom_size_starts_from_it() {
    let mut w = drawing_in("metric");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    open_tab(&mut w, "Page Size");
    choose_option(&mut w, "pagesetup.size.predefined");
    choose_size(&mut w, "a3");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "297 mm", "height": "420 mm"}));
    choose_option(&mut w, "pagesetup.orientation.landscape");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "420 mm", "height": "297 mm"}), "the boxes turn with the orientation");
    assert_eq!(shown(&w, "Pre-defined page size"), "A3:  420 mm x 297 mm");
    choose_option(&mut w, "pagesetup.size.custom");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "420 mm", "height": "297 mm"}), "Custom size starts from the size shown");
    ok(&mut w);
    assert!(is_mm(&mut w, 420.0, 297.0), "{:?}", page_mm(&mut w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Choosing a family picks the smallest size the family lists (Letter, A5, A, Arch A, and B5 for JIS), and its size shows in the greyed boxes; OK makes the page that
/// size. DiaCraft's own smaller sizes, Statement and A6, are passed over.
#[test]
fn a_family_chosen_picks_its_smallest_listed_size() {
    let mut w = drawing_in("metric");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    open_tab(&mut w, "Page Size");
    assert_eq!(size_tab(&w)["family"], "Metric (ISO)");
    choose_family(&mut w, "ansi_engineering");
    assert_eq!(shown(&w, "Pre-defined page size"), "A:  8.5 in x 11 in");
    assert_eq!(size_tab(&w)["preset"], "ansi_a");
    assert_eq!(size_tab(&w)["custom"], json!({"width": "215.9 mm", "height": "279.4 mm"}), "the greyed boxes show that size in the page's unit");
    assert!(!is_enabled(&w, "pagesetup.size.width"));
    for (slug, family, preset, boxes) in [
        ("metric_iso", "Metric (ISO)", "a5", ("148 mm", "210 mm")),
        ("standard", "Standard", "letter", ("215.9 mm", "279.4 mm")),
        ("jis", "JIS", "b5_jis", ("182 mm", "257 mm")),
        ("ansi_architectural", "ANSI Architectural", "arch_a", ("228.6 mm", "304.8 mm")),
        ("ansi_engineering", "ANSI Engineering", "ansi_a", ("215.9 mm", "279.4 mm")),
    ] {
        choose_family(&mut w, slug);
        let tab = size_tab(&w);
        assert_eq!((tab["family"].as_str(), tab["preset"].as_str()), (Some(family), Some(preset)), "{slug}");
        assert_eq!(tab["custom"], json!({"width": boxes.0, "height": boxes.1}), "{slug}");
    }
    choose_family(&mut w, "ansi_engineering");
    let steps = undo_steps(&w);
    ok(&mut w);
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    let (width, height) = page_inches(&mut w);
    assert!(within(width, 8.5) && within(height, 11.0), "{width} by {height}");
    // A size of the list is still chosen by hand after a family.
    let mut w = drawing_in("us");
    run_command(&mut w, "page.auto_size", json!({"on": false}));
    open_tab(&mut w, "Page Size");
    choose_family(&mut w, "metric_iso");
    choose_size(&mut w, "a3");
    assert_eq!(size_tab(&w)["preset"], "a3");
    ok(&mut w);
    assert_eq!(setup(&mut w)["size"]["id"], "a3");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Under No scale (1:1) the Drawing Scale tab's two Page size (in measurement units) boxes are greyed, and live under the other two choices.
#[test]
fn the_real_size_boxes_are_greyed_under_no_scale() {
    let mut w = drawing_in("us");
    open_tab(&mut w, "Drawing Scale");
    assert_eq!(tab_scale(&w)["choice"], "none");
    let live = |w: &Window| (is_enabled(w, "pagesetup.scale.page_width"), is_enabled(w, "pagesetup.scale.page_height"));
    assert_eq!(live(&w), (false, false), "No scale (1:1)");
    for (option, on) in [("pagesetup.scale.predefined", true), ("pagesetup.scale.none", false), ("pagesetup.scale.custom", true)] {
        choose_option(&mut w, option);
        assert_eq!(live(&w), (on, on), "{option}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The label shown while a page edge is dragged with Ctrl is in the unit the Custom size boxes use: millimetres on an A4 drawing, inches on a Letter one.
#[test]
fn the_page_edge_drag_label_is_in_the_unit_of_the_page() {
    for (units, unit, height) in [("metric", "mm", "297.00"), ("us", "in", "11.00")] {
        let mut w = edit_window([1280.0, 900.0]);
        run_command(&mut w, "file.new", json!({"units": units}));
        run_command(&mut w, "page.auto_size", json!({"on": false}));
        run_command(&mut w, "view.fitPage", json!({}));
        w.rest();
        assert!(w.state().window_state()["pageResize"].is_null(), "no drag is on");
        let [x, y, width, page_height] = w.state().shown_page_rect().unwrap();
        let start = egui::Pos2::new(x + width, y + page_height * 0.66);
        let modifiers = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
        move_to(&mut w, start);
        input(&mut w, Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: true, modifiers });
        move_to(&mut w, start + vec2(30.0, 0.0));
        w.step();
        let label = w.state().window_state()["pageResize"].as_str().map(str::to_owned).expect("the drag is on and says its label");
        let words: Vec<&str> = label.split(' ').collect();
        assert_eq!(words.len(), 4, "{label}");
        assert_eq!((words[1], words[3]), ("\u{d7}", unit), "{units}: {label}");
        assert_eq!(words[2], height, "{units}: the height is the page's: {label}");
        assert!(words[0].parse::<f64>().is_ok(), "{label}");
        input(&mut w, Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: false, modifiers });
        w.rest();
        assert!(w.state().window_state()["pageResize"].is_null(), "the drag is over");
    }
}

/// The Page Size tab and the Drawing Scale tab in each state, in a wide and a narrow window, on an A4 and a Letter drawing: nothing panics. With `PAGESIZE_EVIDENCE` set to a
/// folder, each frame is painted there for a person to look at.
#[test]
fn the_page_size_tab_can_be_looked_at_in_each_state() {
    let evidence = std::env::var_os("PAGESIZE_EVIDENCE").map(std::path::PathBuf::from);
    for units in ["metric", "us"] {
        for size in [[1280.0_f32, 900.0], [480.0, 520.0]] {
            let textures = crate::stencils::stencils::Textures::default();
            let session = diacraft_testkit::fixtures::landscape_session();
            let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
            let mut w = crate::support::fast_window_at_with(app, size, 1.0, textures.clone());
            w.rest();
            run_command(&mut w, "file.new", json!({"units": units}));
            run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
            let picture = |w: &mut Window, name: &str| {
                if let Some(dir) = &evidence {
                    std::fs::create_dir_all(dir).unwrap();
                    let file = format!("{units}-{}x{}-{name}.png", size[0], size[1]);
                    crate::stencils::stencils::save_png(&dir.join(file), crate::stencils::stencils::paint(w, &textures));
                }
            };
            open_tab(&mut w, "Page Size");
            picture(&mut w, "page-size-1-expand");
            if size[1] < 800.0 {
                // A short window scrolls the tab: it is looked at as it opens, and the controls out of sight are not pressed.
                open_tab(&mut w, "Drawing Scale");
                picture(&mut w, "drawing-scale-1-no-scale");
                assert_eq!(w.state().ui_panics(), 0);
                continue;
            }
            for (option, name) in [("predefined", "2-predefined"), ("custom", "3-custom"), ("same_as_paper", "4-paper"), ("fit", "5-fit")] {
                choose_option(&mut w, &format!("pagesetup.size.{option}"));
                picture(&mut w, &format!("page-size-{name}"));
            }
            choose_option(&mut w, "pagesetup.size.custom");
            type_into(&mut w, "pagesetup.size.width", "250");
            type_into(&mut w, "pagesetup.size.height", "140");
            picture(&mut w, "page-size-6-custom-typed");
            press(&mut w, "pagesetup.apply");
            w.rest();
            picture(&mut w, "page-size-7-after-apply");
            open_tab(&mut w, "Drawing Scale");
            picture(&mut w, "drawing-scale-1-no-scale");
            choose_option(&mut w, "pagesetup.scale.custom");
            picture(&mut w, "drawing-scale-2-custom");
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}
