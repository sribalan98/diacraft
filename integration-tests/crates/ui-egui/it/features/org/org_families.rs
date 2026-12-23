//! In the window: Org Chart > Shapes > Change Style, the gallery of the families of org chart shapes (the reference's label and control id), beside
//! Card Styles (twelve), and the Arrange Subordinates dialog of a position's right-click menu. Delta 3: the gallery's ten tiles in the
//! reference's order, a family chosen on a page with no position, its stencil opened, and a position dragged from another family's stencil taking the page's family. The pointer is given to egui as a person's would be; what is checked is the chart the command changed.

use egui::{Event, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value as Json, json};

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;

use crate::edit::text::editing::{at, drag_tile_to, edit_window};
use crate::support::{Rest, Window, click, elements_named, fast_window, move_to, press, run_command};

/// The gallery's ten tiles, in the reference's Change Style order and with no Compact.
const FAMILIES: [&str; 10] = ["outline", "tab", "side-bar", "split", "shaded", "round", "stack", "spacious", "underline", "raised"];

// ---- Apply Automatic Layouts to Shape Styles -------------------------------------------------------------------------------------

/// The check item's caption: the reference's words.
const AUTO_LAYOUT: &str = "Apply Automatic Layouts to Shape Styles";

fn drop_at(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap() as u32
}

/// A window with an executive and two managers dropped onto it, on the Org Chart tab.
pub(crate) fn with_chart(size: [f32; 2]) -> (Window, [u32; 3]) {
    let mut w = edit_window(size);
    // At 5 in up the page the executive's middle is inside the canvas of a 1,400 by 900 window at 100% (at 8 in it was above the canvas's top, under the ribbon).
    let boss = drop_at(&mut w, "orgchart.executive", 4.0, 5.0);
    let m1 = drop_at(&mut w, "orgchart.manager", 4.0, 5.0);
    let m2 = drop_at(&mut w, "orgchart.manager", 4.0, 5.0);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    (w, [boss, m1, m2])
}

fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// Opens the gallery, through the folded group when the window folds it.
fn open_gallery(w: &mut Window) {
    if w.state().element("ribbon.Org Chart.OrgChartChangeStyle").is_none() {
        click_on(w, "ribbon.Org Chart.fold.GroupOrgChartShapes");
    }
    press(w, "ribbon.Org Chart.OrgChartChangeStyle");
    w.rest();
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The identity of the drawing's master that the shape `id` of page 1 is an instance of.
fn master_guid(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
    // Its `BaseID`: the `UniqueID` is a GUID of its own.
    master.raw.get("BaseID").unwrap_or_default().to_owned()
}

pub(crate) fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// The family the positions of page 1 are of (`mixed` for several), `None` with none.
fn family_of_page(w: &Window) -> Option<String> {
    diacraft_engine::draw::relayout::org_family::family_of_page(w.state().session().document().unwrap(), 1)
}

/// A window at 100% on a new drawing from the Organization Chart template: an empty page, the Org Chart tab, and only the org chart stencil open.
fn empty_chart_window() -> Window {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({"template": "organization_chart_wizard"})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1400.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    w
}

fn info(w: &mut Window, ids: &[u32]) -> Json {
    w.state_mut().execute("orgchart.info", &json!({"ids": ids})).unwrap()
}

/// With Apply Automatic Layouts to Shape Styles checked, as it starts, a press is two undo steps: "Apply Style", then "Layout".
#[test]
fn the_change_style_gallery_lists_the_ten_families_and_a_press_moves_the_chart_to_one_and_lays_it_out() {
    let (mut w, [boss, ..]) = with_chart([1400.0, 900.0]);
    assert!(w.state().element("ribbon.Org Chart.OrgChartChangeStyle").unwrap().enabled, "Change Style is live on a chart");
    assert!(w.state().element("ribbon.Org Chart.OrgChartCardStyles").is_some(), "beside Card Styles");
    open_gallery(&mut w);
    let tiles = elements_named(&w, "menu.orgchart.family.");
    let names: Vec<String> = tiles.iter().map(|t| t.0.clone()).collect();
    assert_eq!(names, FAMILIES.map(|n| format!("menu.orgchart.family.{n}")), "the reference's Change Style order, no Compact");
    assert!(tiles.iter().all(|t| t.2), "{tiles:?}");
    assert!(master_guid(&w, boss).starts_with("{D1AC0008-"), "an Outline executive: {}", master_guid(&w, boss));
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.orgchart.family.tab");
    assert_eq!(undo_steps(&w), steps + 2, "an Apply Style step and a Layout step");
    assert_eq!(top_step(&w).as_deref(), Some("Layout"));
    // Tab's stencil holds series 386 (0x182).
    assert!(master_guid(&w, boss).starts_with("{D1AC0182-"), "a Tab executive: {}", master_guid(&w, boss));
    assert_eq!(family_of_page(&w), Some("tab".to_owned()), "a Tab chart");
    assert_eq!(info(&mut w, &[])["positions"], 3, "the chart keeps its positions");
    assert!(elements_named(&w, "menu.orgchart.").is_empty(), "the menu closes");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn arrange_subordinates_from_a_positions_menu_asks_how_the_reports_sit_and_ok_arranges_them() {
    let (mut w, [boss, ..]) = with_chart([1400.0, 900.0]);
    // The executive's middle on the screen, read again after a change that lays the chart out.
    let on = |w: &Window| {
        let doc = w.state().session().document().unwrap();
        let corners = diacraft_engine::draw::shape_corners(doc, 1, boss).unwrap();
        let (x, y) = (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0);
        at(w, x, y)
    };
    let on_boss = on(&w);
    run_command(&mut w, "edit.select", json!({"ids": [boss]}));
    right_click(&mut w, on_boss);
    // Arrange Subordinates... stands in the Subordinates submenu.
    press(&mut w, "menu.ShapeAction.SubordinateOptions");
    let menu: Vec<String> = elements_named(&w, "menu.").into_iter().map(|e| e.0).collect();
    assert!(menu.iter().any(|m| m == "menu.ShapeAction.ArrangeSubs"), "the position's own items: {menu:?}");
    let steps = undo_steps(&w);
    press(&mut w, "menu.ShapeAction.ArrangeSubs");
    assert_eq!(undo_steps(&w), steps, "the dialog writes nothing yet");
    click_on(&mut w, "org_arrange.vertical_right");
    click_on(&mut w, "org_arrange.ok");
    assert_eq!(undo_steps(&w), steps + 1, "OK is one undo step");
    assert_eq!(info(&mut w, &[boss])["selected"][0]["arrangement"], "vertical_right");
    assert!(w.state().element("org_arrange.ok").is_none(), "the dialog closes");
    // Cancel writes nothing.
    let on_boss = on(&w);
    right_click(&mut w, on_boss);
    press(&mut w, "menu.ShapeAction.SubordinateOptions");
    press(&mut w, "menu.ShapeAction.ArrangeSubs");
    click_on(&mut w, "org_arrange.horizontal");
    click_on(&mut w, "org_arrange.cancel");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(info(&mut w, &[boss])["selected"][0]["arrangement"], "vertical_right");
}

/// A program's new drawing under the open Arrange Subordinates dialog closes it: its OK would arrange the position that has that number in the new drawing.
#[test]
fn another_drawing_closes_the_arrange_subordinates_dialog() {
    let (mut w, [boss, ..]) = with_chart([1400.0, 900.0]);
    run_command(&mut w, "edit.select", json!({"ids": [boss]}));
    let doc = w.state().session().document().unwrap();
    let corners = diacraft_engine::draw::shape_corners(doc, 1, boss).unwrap();
    let (x, y) = (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0);
    let on_boss = at(&w, x, y);
    right_click(&mut w, on_boss);
    press(&mut w, "menu.ShapeAction.SubordinateOptions");
    press(&mut w, "menu.ShapeAction.ArrangeSubs");
    assert!(w.state().element("org_arrange.ok").is_some(), "the dialog is open");
    run_command(&mut w, "file.new", json!({}));
    assert!(w.state().element("org_arrange.ok").is_none(), "the dialog is about the drawing that was replaced");
}

/// Choosing a family in Change Style opens that family's stencil in the Shapes window, the one shown (provisional), and the page keeps the choice
/// (`orgchart.info`'s `family` and `chosen`); the Org Chart tab stays.
#[test]
fn choosing_a_family_opens_its_stencil_and_the_page_keeps_the_choice() {
    let (mut w, _) = with_chart([1400.0, 900.0]);
    open_gallery(&mut w);
    click_on(&mut w, "menu.orgchart.family.round");
    assert_eq!(w.state_mut().current_stencil().as_deref(), Some("orgchart-round"), "the Round stencil is shown");
    let now = info(&mut w, &[]);
    assert_eq!((now["family"].as_str(), now["chosen"].as_bool()), (Some("round"), Some(true)), "{now}");
    assert!(w.state().element("ribbon.Org Chart.OrgChartChangeStyle").is_some(), "the tab stays");
    assert_eq!(w.state().ui_panics(), 0);
}

/// On a page with no position (the Organization Chart template's), the families' tiles can be chosen: the page keeps the choice in one undo step, the family's stencil opens,
/// and a position dropped from it keeps the family. Before any choice, the Outline tile is the one marked.
#[test]
fn on_an_empty_page_a_family_is_chosen_and_the_next_drop_takes_it() {
    let mut w = empty_chart_window();
    assert_eq!(info(&mut w, &[])["positions"], 0, "an empty page");
    open_gallery(&mut w);
    let tiles = elements_named(&w, "menu.orgchart.family.");
    assert!(!tiles.is_empty() && tiles.iter().all(|t| t.2), "every tile can be chosen on an empty page: {tiles:?}");
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.orgchart.family.round");
    assert_eq!(undo_steps(&w), steps + 1, "the choice is one undo step");
    let now = info(&mut w, &[]);
    assert_eq!((now["family"].as_str(), now["chosen"].as_bool(), now["positions"].as_u64()), (Some("round"), Some(true), Some(0)), "{now}");
    assert_eq!(w.state_mut().current_stencil().as_deref(), Some("orgchart-round"));
    assert!(w.state().element("ribbon.Org Chart.OrgChartChangeStyle").is_some(), "the tab stays with the family's stencil open");
    drag_tile_to(&mut w, "Position", 5.0, 5.0);
    assert_eq!(info(&mut w, &[])["positions"], 1);
    assert_eq!(family_of_page(&w).as_deref(), Some("round"), "a Round drop on a Round page stays Round");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A position dragged from the Round stencil onto an empty page with no choice takes the page's family, Outline (the chart's family, Outline by default): the card
/// shown is an Outline card.
#[test]
fn a_round_position_dragged_onto_an_empty_page_shows_an_outline_card() {
    let mut w = empty_chart_window();
    assert_eq!(info(&mut w, &[])["chosen"], false);
    run_command(&mut w, "stencil.open", json!({"id": "orgchart-round"}));
    assert!(w.state_mut().show_stencil("orgchart-round"));
    w.rest();
    drag_tile_to(&mut w, "Position", 5.0, 5.0);
    assert_eq!(info(&mut w, &[])["positions"], 1);
    assert_eq!(family_of_page(&w).as_deref(), Some("outline"), "the drop took the page's family");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Whether the check item is marked, as the window tells assistive technology. The gallery is opened first when it is not open.
fn auto_layout_marked(w: &mut Window) -> Option<egui::accesskit::Toggled> {
    if w.state().element("menu.LayoutApplyToShapeStyle").is_none() {
        open_gallery(w);
    }
    w.get_by_label(AUTO_LAYOUT).accesskit_node().toggled()
}

/// The middles of the shapes `ids` of page 1.
fn centres(w: &Window, ids: &[u32]) -> Vec<(f64, f64)> {
    let doc = w.state().session().document().unwrap();
    ids.iter()
        .map(|id| {
            let c = diacraft_engine::draw::shape_corners(doc, 1, *id).unwrap();
            (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
        })
        .collect()
}

fn same_places(now: &[(f64, f64)], was: &[(f64, f64)]) -> bool {
    now.len() == was.len() && now.iter().zip(was).all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6)
}

/// The name of the step Undo takes back next.
fn top_step(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// Change Style's last row is **Apply Automatic Layouts to Shape Styles**, a check item, checked at the start. Cleared, a family chosen moves
/// every position to it and each keeps its centre, in one undo step, "Apply Style", the reporting lines kept; the window keeps the mark, and checked again the chart is
/// laid out as a second step, "Layout", on top.
#[test]
fn apply_automatic_layouts_is_the_gallerys_last_row_checked_at_the_start_and_cleared_a_style_moves_no_position() {
    let (mut w, ids) = with_chart([1400.0, 900.0]);
    // The second manager moved off its place by hand: a layout would put it back.
    w.state_mut().execute("shape.move", &json!({"ids": [ids[2]], "dx": 1.5, "dy": -1.0})).unwrap();
    w.rest();
    open_gallery(&mut w);
    let row = w.state().element("menu.LayoutApplyToShapeStyle").map(|e| (e.rect, e.enabled)).expect("the check item is drawn");
    assert!(row.1, "the item can be used where the gallery can");
    let tiles = elements_named(&w, "menu.orgchart.family.");
    assert!(!tiles.is_empty() && tiles.iter().all(|t| t.1.bottom() <= row.0.top()), "the item is below the tiles: {row:?}, {tiles:?}");
    assert_eq!(auto_layout_marked(&mut w), Some(egui::accesskit::Toggled::True), "checked at the start");
    click_on(&mut w, "menu.LayoutApplyToShapeStyle");
    assert_eq!(auto_layout_marked(&mut w), Some(egui::accesskit::Toggled::False), "cleared");
    let (was, steps) = (centres(&w, &ids), undo_steps(&w));
    click_on(&mut w, "menu.orgchart.family.tab");
    assert_eq!(family_of_page(&w), Some("tab".to_owned()), "a Tab chart");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(top_step(&w).as_deref(), Some("Apply Style"));
    let now = centres(&w, &ids);
    assert!(same_places(&now, &was), "no position moved: {now:?}, was {was:?}");
    assert_eq!(info(&mut w, &[])["links"], 2, "the reporting lines stay");
    // The window keeps the mark; checked again, the layout is a step of its own on top.
    assert_eq!(auto_layout_marked(&mut w), Some(egui::accesskit::Toggled::False), "the mark is kept");
    click_on(&mut w, "menu.LayoutApplyToShapeStyle");
    assert_eq!(auto_layout_marked(&mut w), Some(egui::accesskit::Toggled::True));
    click_on(&mut w, "menu.orgchart.family.round");
    assert_eq!(family_of_page(&w), Some("round".to_owned()), "a Round chart");
    assert_eq!(undo_steps(&w), steps + 3, "an Apply Style step and a Layout step");
    assert_eq!(top_step(&w).as_deref(), Some("Layout"));
    assert!(!same_places(&centres(&w, &ids[2..]), &was[2..]), "the moved manager is laid out again");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A program turns the mark with `window.orgChartAutoLayout` (`on`, or a toggle without it), and the gallery shows what it was turned to.
#[test]
fn a_program_turns_the_mark_and_the_gallery_shows_it() {
    let (mut w, _) = with_chart([1400.0, 900.0]);
    assert_eq!(w.state().window_state()["orgChart"]["autoLayout"], true, "checked at the start");
    run_command(&mut w, "window.orgChartAutoLayout", json!({"on": false}));
    assert_eq!(w.state().window_state()["orgChart"]["autoLayout"], false);
    assert_eq!(auto_layout_marked(&mut w), Some(egui::accesskit::Toggled::False));
    // With the menu open, the row shows the mark turned.
    run_command(&mut w, "window.orgChartAutoLayout", json!({}));
    assert_eq!(auto_layout_marked(&mut w), Some(egui::accesskit::Toggled::True), "no `on` turns it");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the families' gallery, written to the folder `ORG_FAMILY_DUMP` names, for a person to look at: Change Style open on an empty chart page, and the Round stencil
/// shown after Round is chosen, with Card Styles beside it. Not a test of anything.
#[test]
#[ignore = "writes pictures of the families' gallery to ORG_FAMILY_DUMP, for a person to look at"]
fn a_look_at_the_change_style_gallery() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("ORG_FAMILY_DUMP").expect("ORG_FAMILY_DUMP names the folder to write to"));
    let textures = Textures::default();
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({"template": "organization_chart_wizard"})).unwrap();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder()
        .with_size([1400.0, 900.0])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    open_gallery(&mut w);
    save_png(&dir.join("1-change-style-on-an-empty-page.png"), paint(&w, &textures));
    click_on(&mut w, "menu.orgchart.family.round");
    drag_tile_to(&mut w, "Position", 5.0, 5.0);
    save_png(&dir.join("2-round-chosen-stencil-shown-and-a-drop.png"), paint(&w, &textures));
    // Apply Automatic Layouts to Shape Styles cleared, the gallery opened again to show the mark.
    open_gallery(&mut w);
    click_on(&mut w, "menu.LayoutApplyToShapeStyle");
    open_gallery(&mut w);
    save_png(&dir.join("3-apply-automatic-layouts-cleared.png"), paint(&w, &textures));
    // A narrow window: the gallery and its last row.
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({"template": "organization_chart_wizard"})).unwrap();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder()
        .with_size([700.0, 720.0])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    open_gallery(&mut w);
    save_png(&dir.join("4-change-style-in-a-narrow-window.png"), paint(&w, &textures));
}
