//! The live preview of the menus and galleries (vector V10): Align, Auto Space, Auto Align, Auto Align & Space, Quick Styles, Container, Callout and Re-Layout Page.
//! The pointer is given to egui as a person's would be. A preview changes nothing of the drawing, and what it draws is what the press draws.
//!
//! With `LIVEPREVIEW_EVIDENCE` set to a folder, each gallery's frame during the preview is saved there as a PNG.

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_ui_egui::{DiacraftApp, PreviewHold};
use egui::{Key, Pos2};
use serde_json::{Value, json};

use crate::dialogs::colors::theme_color::{Shown, recording};
use crate::ribbon::keytips::{alt_tap, typed};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, fast_window_at_with, move_to, run_command};

/// The time the pointer rests on a row before its preview shows.
const REST: Duration = Duration::from_millis(110);

struct Stage {
    w: Window,
    textures: Textures,
    /// The last picture of the page and of the preview.
    page: Shown,
    preview: Shown,
    ids: Vec<u32>,
}

impl Stage {
    /// Lets the pictures and the outlines of a finished edit catch up.
    fn settle(&mut self) {
        self.w.rest();
        self.w.advance(Duration::from_secs(3));
        self.w.rest();
    }

    fn tab(&mut self, tab: &str) {
        run_command(&mut self.w, "window.tab", json!({"tab": tab}));
    }

    fn centre(&self, element: &str) -> Pos2 {
        self.w.state().element(element).unwrap_or_else(|| panic!("{element} is not drawn")).rect.center()
    }

    fn open(&mut self, control: &str) {
        let at = self.centre(control);
        click(&mut self.w, at);
        self.w.rest();
    }

    /// Moves the pointer onto `at` and lets the rest time pass.
    fn rest_on(&mut self, at: Pos2) {
        move_to(&mut self.w, at);
        self.w.advance(REST);
        self.w.step();
        self.w.rest();
    }

    fn hover(&mut self, element: &str) {
        let at = self.centre(element);
        self.rest_on(at);
    }

    fn previewing(&self) -> bool {
        self.w.state().canvas_report().preview
    }

    /// What a preview must not change: the drawing, its revision, the undo and redo lists and the unsaved mark.
    fn drawing(&self) -> Value {
        let s = self.w.state().session();
        let history = s.history().unwrap();
        json!({
            "revision": s.revision(),
            "undo": history.undo_len(),
            "redo": history.redo_len(),
            "dirty": s.is_dirty(),
        })
    }

    fn save_evidence(&self, name: &str) {
        if let Some(dir) = std::env::var_os("LIVEPREVIEW_EVIDENCE") {
            save_png(&std::path::Path::new(&dir).join(format!("{name}.png")), paint(&self.w, &self.textures));
        }
    }

    /// Points at `tile` of the menu `control` opens: the page shows what the press makes, nothing of the drawing changes, and the press makes one step whose picture is the
    /// preview's.
    fn preview_then_press(&mut self, name: &str, control: &str, tile: &str) {
        let document = self.w.state().session().document().unwrap().clone();
        let before = self.drawing();
        let plain = self.page.lock().unwrap().as_ref().unwrap().2.rgba_premul.clone();
        self.open(control);
        self.hover(tile);
        assert!(self.previewing(), "{name}: no preview: {}", self.w.state().canvas_report().preview);
        assert_eq!(self.w.state().session().document().unwrap(), &document, "{name}: the preview changed the drawing");
        assert_eq!(self.drawing(), before, "{name}: the preview changed the history or the revision");
        let shown = self.preview.lock().unwrap().as_ref().unwrap().2.rgba_premul.clone();
        assert_ne!(shown, plain, "{name}: the preview looks like the page as it was");
        self.save_evidence(name);
        let at = self.centre(tile);
        click(&mut self.w, at);
        self.settle();
        assert!(!self.previewing(), "{name}: the preview stays after the press");
        assert_eq!(self.w.state().session().history().unwrap().undo_len(), before["undo"].as_u64().unwrap() as usize + 1, "{name}: one step");
        let pressed = self.page.lock().unwrap().as_ref().unwrap().2.rgba_premul.clone();
        assert_eq!(pressed, shown, "{name}: the preview is not what the press draws");
        assert_eq!(self.w.state().ui_panics(), 0);
    }

    /// The same, with the selection put back as it was after an undo.
    fn take_back(&mut self) {
        run_command(&mut self.w, "edit.undo", json!({}));
        let ids = self.ids.clone();
        self.w.state_mut().select(&ids);
        self.settle();
    }
}

impl Stage {
    /// Moves the pointer onto `at` and lets the rest time pass, without waiting for a preview that is held back.
    fn point_at_held(&mut self, at: Pos2) {
        move_to(&mut self.w, at);
        self.w.advance(REST);
        self.w.step();
        self.w.rest_holding();
    }

    fn preview_state(&self) -> Value {
        self.w.state().window_state()["themePreview"].clone()
    }
}

/// A window on a themed drawing of three rectangles joined in a chain, all selected, at half size.
fn stage() -> Stage {
    stage_on(|app| app)
}

/// The same, on the app that `configure` makes of the one the window would have.
fn stage_on(configure: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Stage {
    let (page_make, page, _) = recording();
    let (preview_make, preview, _) = recording();
    let textures = Textures::default();
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let app = configure(DiacraftApp::new(session, None).with_inline_pictures(page_make).with_inline_theme_preview(preview_make));
    let mut w = fast_window_at_with(app, [1600.0, 900.0], 1.0, textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 50}));
    let page_id = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let drop = |w: &mut Window, x: f64, y: f64| {
        let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page_id, "x": x, "y": y})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let ids = vec![drop(&mut w, 2.0, 2.0), drop(&mut w, 4.5, 2.4), drop(&mut w, 7.3, 1.7)];
    for pair in ids.windows(2) {
        w.state_mut().execute("connector.add", &json!({"from": {"id": pair[0]}, "to": {"id": pair[1]}, "page": page_id})).unwrap();
    }
    w.state_mut().execute("theme.apply", &json!({"theme": "tidepool"})).unwrap();
    w.state_mut().select(&ids);
    let mut s = Stage { w, textures, page, preview, ids };
    s.settle();
    s
}

#[test]
fn align_and_auto_space_show_what_their_press_makes() {
    let mut s = stage();
    for (name, control, row) in [
        ("align-left", "ribbon.Home.AlignGallery", "menu.AlignShapesLeft"),
        ("align-middle", "ribbon.Home.AlignGallery", "menu.AlignShapesMiddle"),
        ("auto-align", "ribbon.Home.AlignGallery", "menu.AutoAlign"),
        ("auto-space", "ribbon.Home.PositionMenu", "menu.AutoSpace"),
        ("distribute-horizontally", "ribbon.Home.PositionMenu", "menu.DistributeCenter"),
        ("distribute-vertically", "ribbon.Home.PositionMenu", "menu.DistributeMiddle"),
        ("auto-align-and-space", "ribbon.Home.PositionMenu", "menu.AutoAlignAndSpace"),
    ] {
        s.preview_then_press(name, control, row);
        s.take_back();
    }
}

#[test]
fn quick_styles_show_what_their_press_makes() {
    let mut s = stage();
    s.preview_then_press("quick-style", "ribbon.Home.ShapeStylesGallery", "menu.quickstyle.1.2");
    s.take_back();
    s.preview_then_press("quick-style-variant", "ribbon.Home.ShapeStylesGallery", "menu.quickstyle.variant.2");
}

#[test]
fn a_container_and_a_callout_show_what_their_press_makes() {
    let mut s = stage();
    s.tab("Insert");
    s.preview_then_press("container", "ribbon.Insert.ContainerGallery", "menu.container.tint");
    s.take_back();
    s.tab("Insert");
    s.preview_then_press("callout", "ribbon.Insert.CalloutGallery", "menu.callout.box_line");
}

#[test]
fn re_layout_page_shows_what_its_press_makes() {
    let mut s = stage();
    s.tab("Design");
    s.preview_then_press("relayout", "ribbon.Design.PageRelayoutGallery", "menu.relayout.flowchart.left_to_right");
}

#[test]
fn a_preview_waits_for_the_pointer_to_rest_for_a_tenth_of_a_second() {
    let mut s = stage();
    s.open("ribbon.Home.AlignGallery");
    let at = s.centre("menu.AlignShapesLeft");
    move_to(&mut s.w, at);
    s.w.step();
    s.w.rest();
    assert!(!s.previewing(), "no preview the moment the pointer comes");
    s.w.advance(Duration::from_millis(60));
    s.w.step();
    s.w.rest();
    assert!(!s.previewing(), "no preview before a tenth of a second");
    s.w.advance(Duration::from_millis(50));
    s.w.step();
    s.w.rest();
    assert!(s.previewing(), "a tenth of a second has passed");
}

#[test]
fn the_page_is_as_it_was_when_the_pointer_leaves_escape_closes_the_menu_or_a_click_goes_elsewhere() {
    let mut s = stage();
    let before = s.drawing();
    let area = s.w.state().element("canvas").unwrap().rect;
    let empty = area.right_bottom() - egui::vec2(40.0, 40.0);
    // The pointer leaves the row.
    s.open("ribbon.Home.AlignGallery");
    s.hover("menu.AlignShapesLeft");
    assert!(s.previewing());
    move_to(&mut s.w, empty);
    s.w.rest();
    assert!(!s.previewing(), "the pointer left the row");
    // Escape closes the menu.
    s.hover("menu.AlignShapesTop");
    assert!(s.previewing());
    s.w.key_press(Key::Escape);
    s.w.rest();
    assert!(!s.previewing(), "Escape");
    assert!(s.w.state().element("menu.AlignShapesTop").is_none(), "the menu is closed");
    // A click elsewhere closes it.
    s.open("ribbon.Home.AlignGallery");
    s.hover("menu.AlignShapesRight");
    assert!(s.previewing());
    click(&mut s.w, empty);
    s.w.rest();
    assert!(!s.previewing(), "a click elsewhere");
    assert_eq!(s.drawing(), before);
}

#[test]
fn a_greyed_row_previews_nothing_and_a_command_that_opens_a_dialog_previews_nothing() {
    let mut s = stage();
    let first = s.ids[..1].to_vec();
    s.w.state_mut().select(&first);
    s.settle();
    s.open("ribbon.Home.AlignGallery");
    s.hover("menu.AlignShapesLeft");
    assert!(!s.previewing(), "one shape: Align Left is greyed");
    s.w.key_press(Key::Escape);
    s.w.rest();
    s.open("ribbon.Home.PositionMenu");
    s.hover("menu.SpacingOptionsDialog");
    assert!(!s.previewing(), "a row that opens a dialog");
}

#[test]
fn a_menu_opened_by_the_keys_under_a_still_pointer_previews_nothing_until_the_pointer_moves() {
    let mut s = stage();
    // Where Auto Space appears.
    s.open("ribbon.Home.PositionMenu");
    let at = s.centre("menu.AutoSpace");
    s.w.key_press(Key::Escape);
    s.w.rest();
    move_to(&mut s.w, at);
    s.w.rest();
    alt_tap(&mut s.w);
    typed(&mut s.w, Key::H, "h");
    typed(&mut s.w, Key::O, "o");
    assert!(s.w.state().element("menu.AutoSpace").is_some(), "the Position menu is open");
    s.w.advance(REST);
    s.w.step();
    s.w.rest();
    assert!(!s.previewing(), "the pointer lies where the row appeared and has not moved");
    s.rest_on(at + egui::vec2(3.0, 0.0));
    assert!(s.previewing(), "the pointer moved");
}

#[test]
fn the_selection_marks_are_hidden_while_a_preview_shows_and_come_back_with_the_page() {
    let mut s = stage();
    // A point just outside the lower left corner of the first selected shape, where a handle stands: Align Left does not move that shape.
    let corner = s.w.state().screen_point_at((2.0 - 0.75, 2.0 - 0.5)).unwrap() + egui::vec2(-3.0, 3.0);
    let pixel = |s: &Stage| {
        let (width, _, frame) = paint(&s.w, &s.textures);
        frame[corner.y as usize * width + corner.x as usize]
    };
    let marked = pixel(&s);
    s.open("ribbon.Home.AlignGallery");
    s.hover("menu.AlignShapesLeft");
    assert!(s.previewing());
    let shown = pixel(&s);
    assert_ne!(shown, marked, "the handle at the corner is hidden");
    let empty = s.w.state().element("canvas").unwrap().rect.right_bottom() - egui::vec2(40.0, 40.0);
    move_to(&mut s.w, empty);
    s.w.rest();
    assert!(!s.previewing());
    assert_eq!(pixel(&s), marked, "and comes back with the page");
}

#[test]
fn a_preview_is_made_once_for_a_tile_and_not_again_each_frame() {
    let mut s = stage();
    s.open("ribbon.Home.AlignGallery");
    s.hover("menu.AlignShapesLeft");
    let made = s.w.state().window_state()["themePreview"]["made"].as_u64().unwrap();
    assert_eq!(made, 1);
    for _ in 0..5 {
        s.w.step();
    }
    assert_eq!(s.w.state().window_state()["themePreview"]["made"].as_u64().unwrap(), 1);
}

#[test]
fn a_page_past_the_previews_shapes_says_so_and_the_press_still_works() {
    let (page_make, _, _) = recording();
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 5.0})).unwrap();
    session
        .edit("many", |doc| {
            let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
            let mut shapes: Vec<_> = page.shapes.iter().cloned().collect();
            let model = std::sync::Arc::clone(&shapes[0]);
            for k in 1..=diacraft_engine::theme::MAX_PREVIEW_SHAPES as u32 {
                let mut shape = (*model).clone();
                shape.id = 100 + k;
                shapes.push(std::sync::Arc::new(shape));
            }
            page.shapes = diacraft_engine::doc::ShapeList::from_vec(shapes);
            Ok(())
        })
        .unwrap();
    let app = DiacraftApp::new(session, None).with_inline_pictures(page_make);
    let mut w = fast_window_at_with(app, [1600.0, 900.0], 1.0, Textures::default());
    w.rest();
    w.state_mut().select(&[1, 2]);
    w.rest();
    let at = w.state().element("ribbon.Home.AlignGallery").unwrap().rect.center();
    click(&mut w, at);
    w.rest();
    let at = w.state().element("menu.AlignShapesLeft").unwrap().rect.center();
    move_to(&mut w, at);
    w.advance(REST);
    w.step();
    w.rest();
    assert!(!w.state().canvas_report().preview);
    let refused = w.state().window_state()["themePreview"]["refused"].as_str().unwrap_or_default().to_owned();
    assert!(refused.contains("no preview is made") && refused.contains("press it to see it"), "{refused}");
    let undo = w.state().session().history().unwrap().undo_len();
    click(&mut w, at);
    w.rest();
    assert_eq!(w.state().session().history().unwrap().undo_len(), undo + 1);
}

#[test]
fn a_theme_tile_still_shows_at_once_as_before() {
    let mut s = stage();
    s.tab("Design");
    let themes = s.w.state_mut().execute("theme.list", &json!({})).unwrap();
    let id = themes["themes"][1]["id"].as_str().unwrap().to_owned();
    let at = s.centre(&format!("ribbon.Design.theme.{id}"));
    move_to(&mut s.w, at);
    s.w.step();
    s.w.rest();
    assert!(s.previewing(), "a theme tile has no waiting time");
}

/// A window whose previews are made by a thread that waits for `hold`.
fn held_stage(hold: &Arc<PreviewHold>) -> Stage {
    stage_on(|app| app.with_preview_hold(Arc::clone(hold)))
}

#[test]
fn nothing_shows_until_the_copy_is_made_and_the_copy_of_a_row_the_pointer_left_is_dropped() {
    let hold = PreviewHold::closed();
    let mut s = held_stage(&hold);
    let before = s.drawing();
    s.open("ribbon.Home.AlignGallery");
    let left = s.centre("menu.AlignShapesLeft");
    s.point_at_held(left);
    assert_eq!(s.preview_state()["pending"], json!(true), "the copy is being made");
    assert!(!s.previewing(), "nothing shows until the copy is made");
    // The pointer goes on to another row: that row's copy waits behind the first, which is dropped when it is made.
    let top = s.centre("menu.AlignShapesTop");
    s.point_at_held(top);
    assert!(!s.previewing());
    hold.open();
    s.w.rest();
    assert!(s.previewing(), "the copy of the row the pointer is on is shown");
    let state = s.preview_state();
    assert!(state["showing"].as_str().unwrap().contains("\"how\":\"top\""), "{state}");
    assert_eq!(state["made"], json!(1), "the copy of Align Left was dropped, not shown");
    assert_eq!(state["pending"], json!(false));
    assert_eq!(s.drawing(), before);
}

#[test]
fn a_pointer_that_comes_back_to_a_row_in_time_finds_its_copy_made() {
    let hold = PreviewHold::closed();
    let mut s = held_stage(&hold);
    s.open("ribbon.Home.AlignGallery");
    let left = s.centre("menu.AlignShapesLeft");
    s.point_at_held(left);
    let area = s.w.state().element("canvas").unwrap().rect;
    move_to(&mut s.w, area.right_bottom() - egui::vec2(40.0, 40.0));
    s.w.rest_holding();
    assert_eq!(s.preview_state()["pending"], json!(true), "the copy is still being made when the pointer is off the row");
    s.point_at_held(left);
    hold.open();
    s.w.rest();
    assert!(s.previewing());
    assert_eq!(s.preview_state()["made"], json!(1), "one copy served both visits");
}

#[test]
fn the_preview_of_the_tile_before_stays_a_moment_while_the_next_is_made_and_then_the_page_shows_its_own() {
    let hold = PreviewHold::closed();
    hold.open();
    let mut s = held_stage(&hold);
    s.tab("Design");
    let themes = s.w.state_mut().execute("theme.list", &json!({})).unwrap();
    let ids: Vec<String> = [1, 2].map(|n| themes["themes"][n]["id"].as_str().unwrap().to_owned()).into();
    let tile = |s: &Stage, n: usize| s.centre(&format!("ribbon.Design.theme.{}", ids[n]));
    let first = tile(&s, 0);
    move_to(&mut s.w, first);
    s.w.step();
    s.w.rest();
    assert!(s.previewing());
    assert!(s.preview_state()["showing"].as_str().unwrap().contains(&format!("\"{}\"", ids[0])), "{}", s.preview_state());
    // The next tile's copy is held back: the first tile's preview stays for a moment, and is then let go.
    hold.close();
    let second = tile(&s, 1);
    move_to(&mut s.w, second);
    s.w.step();
    assert!(s.previewing(), "the page does not flicker to its own picture between tiles");
    assert!(s.preview_state()["showing"].as_str().unwrap().contains(&format!("\"{}\"", ids[0])));
    s.w.advance(Duration::from_millis(200));
    s.w.step();
    assert!(!s.previewing(), "the first tile's preview is not kept while the second is made");
    assert_eq!(s.preview_state()["pending"], json!(true));
    hold.open();
    s.w.rest();
    assert!(s.previewing());
    assert!(s.preview_state()["showing"].as_str().unwrap().contains(&format!("\"{}\"", ids[1])), "{}", s.preview_state());
}
