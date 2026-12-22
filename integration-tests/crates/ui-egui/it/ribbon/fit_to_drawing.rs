//! Fit to Drawing in the window: Design › Page Setup › Size › **Fit to Drawing** runs `page.fit_to_drawing` on the page in
//! view, and the Page Setup dialog's Page Size tab's **Size to fit drawing contents** sets the draft so that OK fits the page in the
//! dialog's one undo step, the Preview showing the fitted page first.
//!
//! What a test checks is what the window reports (`pageSetupSize`, `pageSetupPreview`, `ui.elements`, the notice) and the document the clicks changed. The size a
//! fit gives is the engine's own plan (`diacraft_engine::draw::plan_fit`), so these tests hold the window to the engine and not to numbers of their own.

use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, click, press, run_command};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is no number"))
}

/// A drawing at 100% on the Design tab (Letter on its side, Auto Size off).
fn design_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

/// `page.setup` of the page on view (a query).
fn setup(w: &mut Window) -> Value {
    w.state_mut().execute("page.setup", &json!({})).unwrap()
}

fn drop_at(w: &mut Window, x: f64, y: f64) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}));
}

/// The page on paper that Fit to Drawing gives page 1 as the drawing is now, by the engine's own plan.
fn planned(w: &Window) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let plan = diacraft_engine::draw::plan_fit(doc, 1, None).unwrap().expect("the page shows shapes");
    (plan.width, plan.height)
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
}

fn open_tab(w: &mut Window, tab: &str) {
    run_command(w, "window.pageSetup", json!({"tab": tab}));
    w.rest();
    assert_eq!(w.state().window_state()["pageSetup"], tab);
}

fn ok(w: &mut Window) {
    press(w, "pagesetup.ok");
    w.rest();
    assert!(w.state().window_state()["pageSetup"].is_null(), "OK closes the dialog: {}", w.state().window_state()["pageSetup"]);
}

/// Design › Size › Fit to Drawing, clicked. The frames after the click are stepped and not rested: a rest runs the window's clock on until a notice has gone.
fn fit_from_the_ribbon(w: &mut Window) {
    press(w, "ribbon.Design.PageSize");
    assert!(is_enabled(w, "menu.PageFitToDrawing"), "Fit to Drawing works");
    click_on(w, "menu.PageFitToDrawing");
    w.step();
    w.step();
}

/// How many steps undo can take back.
fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

// ---- the ribbon ------------------------------------------------------------------------------------------------------

/// Size › Fit to Drawing gives the page in view the size of its shapes and margins, turns Auto Size off, puts the whole page in view, and is one undo step.
#[test]
fn fit_to_drawing_on_the_ribbon_fits_the_page_in_view_and_turns_auto_size_off() {
    let mut w = design_window();
    drop_at(&mut w, 3.0, 4.0);
    drop_at(&mut w, 7.0, 5.0);
    run_command(&mut w, "page.auto_size", json!({"on": true}));
    let before = setup(&mut w);
    let (width, height) = planned(&w);
    let revision = w.state().session().revision();
    fit_from_the_ribbon(&mut w);
    w.rest();
    assert_eq!(w.state().session().revision(), revision + 1, "one command");
    let fitted = setup(&mut w);
    assert!(near(number(&fitted["width"]), width) && near(number(&fitted["height"]), height), "{fitted} is not {width} by {height}");
    assert_eq!(fitted["auto_size"], false, "Fit to Drawing turns Auto Size off");
    assert_ne!(w.get_by_label("Auto Size").accesskit_node().toggled(), Some(Toggled::True), "the Auto Size button reads off");
    let area = rect_of(&w, "canvas");
    assert!(area.contains_rect(w.state().canvas_report().page.unwrap()), "the whole page is in view");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before, "one undo step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// On a page with no shapes, Fit to Drawing changes nothing and the status bar says why.
#[test]
fn fit_to_drawing_on_a_page_with_no_shapes_says_so() {
    let mut w = design_window();
    let before = setup(&mut w);
    let revision = w.state().session().revision();
    fit_from_the_ribbon(&mut w);
    assert_eq!(w.state().session().revision(), revision, "nothing changed");
    assert_eq!(setup(&mut w), before);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("no shapes"), "the notice says why: {notice:?}");
}

// ---- the Page Setup dialog's Page Size tab --------------------------------------------------------------------------

/// Size to fit drawing contents is quiet on a page with no shapes, and works on a page with some.
#[test]
fn size_to_fit_drawing_contents_works_on_a_page_with_shapes() {
    let mut w = design_window();
    open_tab(&mut w, "Page Size");
    assert!(!is_enabled(&w, "pagesetup.size.fit"), "a page with no shapes has nothing to fit to");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    drop_at(&mut w, 3.0, 4.0);
    open_tab(&mut w, "Page Size");
    assert!(is_enabled(&w, "pagesetup.size.fit"));
    w.get_by_label("Size to fit drawing contents");
}

/// Choosing Size to fit drawing contents sets the draft: the Preview shows the fitted page before OK, nothing is sent before it, and OK fits the page in one undo
/// step with Auto Size off, the page what the Preview showed.
#[test]
fn size_to_fit_drawing_contents_shows_the_fitted_page_and_ok_fits_it_in_one_undo_step() {
    let mut w = design_window();
    drop_at(&mut w, 3.0, 4.0);
    drop_at(&mut w, 7.0, 5.0);
    run_command(&mut w, "page.auto_size", json!({"on": true}));
    let before = setup(&mut w);
    let (width, height) = planned(&w);
    let revision = w.state().session().revision();
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.fit");
    w.rest();
    let tab = w.state().window_state()["pageSetupSize"].clone();
    assert_eq!(tab["choice"], "fit", "{tab}");
    assert_eq!(w.get_by_label("Size to fit drawing contents").accesskit_node().toggled(), Some(Toggled::True));
    let shown = w.state().window_state()["pageSetupPreview"].clone();
    assert!(
        near(number(&shown["page"]["width"]), width) && near(number(&shown["page"]["height"]), height),
        "the Preview shows the fitted page: {shown}"
    );
    assert_eq!(w.state().session().revision(), revision, "nothing is sent before OK");
    ok(&mut w);
    let fitted = setup(&mut w);
    assert!(near(number(&fitted["width"]), width) && near(number(&fitted["height"]), height), "{fitted}");
    assert_eq!(fitted["auto_size"], false);
    assert_eq!(w.state().session().revision(), revision + 1, "one undo step");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Size to fit drawing contents with a new drawing scale chosen on the Drawing Scale tab: OK sends the scale first and fits the page at it, in one undo step, and
/// the Preview showed that page.
#[test]
fn size_to_fit_drawing_contents_fits_at_the_scale_the_draft_chooses() {
    let mut w = design_window();
    drop_at(&mut w, 3.0, 4.0);
    let (before, steps) = (setup(&mut w), undo_steps(&w));
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.fit");
    open_tab(&mut w, "Drawing Scale");
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    let shown = w.state().window_state()["pageSetupPreview"].clone();
    ok(&mut w);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let fitted = setup(&mut w);
    assert!(near(number(&fitted["width"]), number(&shown["page"]["width"])), "{fitted} {shown}");
    assert!(near(number(&fitted["height"]), number(&shown["page"]["height"])), "{fitted} {shown}");
    let doc = w.state().session().document().unwrap();
    let plan = diacraft_engine::draw::plan_fit(doc, 1, None).unwrap().unwrap();
    assert!(near(plan.width, number(&fitted["width"])) && near(plan.height, number(&fitted["height"])), "the page fits its drawing at the new scale");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before, "undo takes the scale and the fit back together");
}

/// The Page Size tab with Size to fit drawing contents chosen, and the Size menu, for a person to look at (pictures written when FITTODRAWING_EVIDENCE names a folder).
#[test]
fn the_fit_choice_and_the_size_menu_can_be_looked_at() {
    let evidence = std::env::var_os("FITTODRAWING_EVIDENCE").map(std::path::PathBuf::from);
    let textures = crate::stencils::stencils::Textures::default();
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    drop_at(&mut w, 3.0, 4.0);
    drop_at(&mut w, 7.0, 5.0);
    let save = |w: &Window, name: &str| {
        if let Some(dir) = &evidence {
            std::fs::create_dir_all(dir).unwrap();
            crate::stencils::stencils::save_png(&dir.join(name), crate::stencils::stencils::paint(w, &textures));
        }
    };
    press(&mut w, "ribbon.Design.PageSize");
    w.rest();
    assert!(is_enabled(&w, "menu.PageFitToDrawing"));
    save(&w, "size-menu.png");
    click_on(&mut w, "menu.PageFitToDrawing");
    w.rest();
    save(&w, "after-fit.png");
    run_command(&mut w, "edit.undo", json!({}));
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.fit");
    w.rest();
    save(&w, "page-size-tab-fit.png");
    let content = rect_of(&w, "pagesetup.content");
    assert!(content.contains_rect(rect_of(&w, "pagesetup.size.fit")), "the choice is inside the tab's content");
    assert_eq!(w.state().ui_panics(), 0);
}
