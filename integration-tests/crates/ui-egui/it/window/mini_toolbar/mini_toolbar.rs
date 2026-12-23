//! The mini toolbar of shapes: a strip of the ribbon's own controls over the drawing's right-click menu. The pointer and
//! the keyboard are given to the window as a person's would be, and what is checked is the strip, its menus and the drawing.

use diacraft_engine::draw::pen::Tool as PenTool;
use diacraft_engine::formatting::{ShapeLook, VAlign, look_of};
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, Pos2, Rect};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{at, click_at, drag_tile_to, edit_window, frame_of, key, shape_ids};
use crate::support::{Rest, Window, click, move_to, press, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The strip's controls in reading order, by id: the top band, Styles, the bottom band.
const STRIP: [&str; 13] = [
    "DrawingToolsMenu",
    "FontSizeIncrease",
    "FontSizeDecrease",
    "Bold",
    "Italic",
    "FormatPainter",
    "ReplaceShape",
    "MiniStyles",
    "ConnectorTool",
    "MiniAlignText",
    "MiniAlign",
    "MiniBringToFront",
    "MiniSendToBack",
];

/// The four parts of the two order buttons.
const ORDER: [&str; 4] = ["MiniBringToFront.main", "MiniBringToFront.menu", "MiniSendToBack.main", "MiniSendToBack.menu"];

pub(crate) fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

pub(crate) fn right_click_at(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    right_click(w, pos);
}

/// A press and release at a point of the page, with no wait for the window to rest.
pub(crate) fn click_page(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    click(w, pos);
}

/// The name of the widget that has the keyboard's focus.
pub(crate) fn focused_name(w: &Window) -> Option<String> {
    w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label())
}

pub(crate) fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

pub(crate) fn look(w: &Window, id: u32) -> ShapeLook {
    look_of(w.state().session().document().unwrap(), page_id(w), &[id]).unwrap().remove(0)
}

pub(crate) fn undo_len(w: &Window) -> usize {
    w.state().session().history().map(|h| h.undo_len()).unwrap()
}

/// Two rectangles dropped from the Shapes window, at (3, 5) and (7, 5) inches.
pub(crate) fn two_rectangles(w: &mut Window) -> (u32, u32) {
    drag_tile_to(w, "Rectangle", 3.0, 5.0);
    drag_tile_to(w, "Rectangle", 7.0, 5.0);
    let ids = shape_ids(w);
    assert_eq!(ids.len(), 2, "two rectangles: {ids:?}");
    (ids[0], ids[1])
}

/// The strip's rectangle, when it is open.
pub(crate) fn strip(w: &Window) -> Option<Rect> {
    w.state().element("mini_toolbar").map(|e| e.rect)
}

/// Whether the control `name` of the strip (`Bold`, or `MiniBringToFront.main`) can be used.
pub(crate) fn live(w: &Window, name: &str) -> bool {
    w.state().element(&format!("ribbon.mini.{name}")).unwrap_or_else(|| panic!("{name} is not in the strip")).enabled
}

pub(crate) fn place_of(w: &Window, name: &str) -> Rect {
    w.state().element(&format!("ribbon.mini.{name}")).unwrap_or_else(|| panic!("{name} is not in the strip")).rect
}

fn menu_top(w: &Window) -> f32 {
    w.state().element("menu.CanvasCut").or_else(|| w.state().element("menu.CanvasGridMenu")).expect("the menu is open").rect.top()
}

pub(crate) fn closed(w: &Window) -> bool {
    strip(w).is_none()
}

// ---- opening and placing it -----------------------------------------------------------------------------------------------

/// The strip stands above the menu with the controls of R8 in their bands, Styles at the right as tall as both.
#[test]
fn a_right_click_on_a_shape_opens_the_strip_over_its_menu_with_the_thirteen_controls() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    assert!(closed(&w));
    right_click_at(&mut w, 3.0, 5.0);
    let strip = strip(&w).expect("the strip opens with the menu");
    let gap = menu_top(&w) - strip.bottom();
    assert!((8.0..24.0).contains(&gap), "the strip stands about 8 points over the menu's frame: {gap}");
    let cut = w.state().element("menu.CanvasCut").unwrap().rect;
    assert!((cut.left() - strip.left()).abs() < 14.0, "its left edge is the menu's: {strip:?} {cut:?}");
    let rects: Vec<(&str, Rect)> = STRIP.iter().map(|id| (*id, place_of(&w, id))).collect();
    let tall = rects.iter().find(|(id, _)| *id == "MiniStyles").unwrap().1;
    assert!(tall.height() > 40.0, "Styles is as tall as both bands: {tall:?}");
    let band = |top: bool| -> Vec<&str> {
        let mut row: Vec<&(&str, Rect)> = rects.iter().filter(|(id, r)| *id != "MiniStyles" && (r.center().y < tall.center().y) == top).collect();
        row.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
        row.into_iter().map(|(id, _)| *id).collect()
    };
    assert_eq!(band(true), ["DrawingToolsMenu", "FontSizeIncrease", "FontSizeDecrease", "Bold", "Italic", "FormatPainter", "ReplaceShape"]);
    assert_eq!(band(false), ["ConnectorTool", "MiniAlignText", "MiniAlign", "MiniBringToFront", "MiniSendToBack"]);
    assert!(rects.iter().filter(|(id, _)| *id != "MiniStyles").all(|(_, r)| r.left() < tall.left()), "Styles stands at the right end");
    for (id, r) in &rects {
        assert!(strip.contains_rect(*r), "{id} is inside the strip");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The strip is a toolbar named "Mini toolbar" holding the thirteen names once each; a split button's second part is named after it with "options", and Bold has a pressed state.
#[test]
fn the_strip_is_a_toolbar_named_mini_toolbar_whose_controls_have_their_names() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    let mut names: Vec<String> =
        w.get_by_role_and_label(Role::Toolbar, "Mini toolbar").get_all_by_role(Role::Button).filter_map(|n| n.accesskit_node().label()).collect();
    names.sort();
    let mut expected = vec![
        // Drawing Tools' own part is named as the tool it runs, Rectangle in a new window, and its arrow as the menu.
        "Rectangle",
        "Drawing Tools",
        "Increase Font Size",
        "Decrease Font Size",
        "Bold",
        "Italic",
        "Format Painter",
        "Change Shape",
        "Styles",
        "Connector",
        "Align Text",
        "Align",
        "Bring to Front",
        "Bring to Front options",
        "Send to Back",
        "Send to Back options",
    ];
    expected.sort_unstable();
    assert_eq!(names, expected);
    let bold =
        |w: &Window| w.get_by_role_and_label(Role::Toolbar, "Mini toolbar").get_by_role_and_label(Role::Button, "Bold").accesskit_node().toggled();
    assert_eq!(bold(&w), Some(Toggled::False), "Bold has a pressed state");
    press(&mut w, "ribbon.mini.Bold");
    w.rest();
    assert_eq!(bold(&w), Some(Toggled::True), "and shows it pressed");
}

/// A right click near the window's right edge moves the strip left until its right edge is 4 points inside the window; the strip and the menu never meet.
#[test]
fn near_the_right_edge_the_strip_moves_left_and_stays_above_the_menu() {
    let mut w = edit_window([1000.0, 700.0]);
    right_click(&mut w, Pos2::new(990.0, 400.0));
    let strip_rect = strip(&w).expect("a blank part of the page has a strip too");
    assert!(strip_rect.right() <= 996.0 + 0.5, "{strip_rect:?}");
    assert!(strip_rect.right() >= 996.0 - 12.0, "and only as far left as it must: {strip_rect:?}");
    assert!(strip_rect.bottom() < menu_rows(&w).top(), "above the menu: {strip_rect:?}");
    assert!(!strip_rect.intersects(menu_rows(&w)));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(closed(&w));
}

/// The rectangle the rows of the open menu fill.
fn menu_rows(w: &Window) -> Rect {
    let rows = w
        .state()
        .elements()
        .iter()
        .filter(|e| e.name.starts_with("menu."))
        .map(|e| e.rect)
        .fold(None, |all: Option<Rect>, r| Some(all.map_or(r, |a| a.union(r))));
    rows.expect("the menu is open")
}

/// Where the menu has no room above it and none below it (the window is no taller than the shape's menu), the menu is moved down and the strip stands above it; the two rectangles
/// do not meet and both are inside the window.
#[test]
fn where_there_is_no_room_above_or_below_the_menu_the_menu_is_moved_down() {
    let mut w = edit_window([1000.0, 380.0]);
    let page = page_id(&w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 5.5, "y": 4.25})).unwrap();
    assert!(dropped["id"].as_u64().is_some());
    w.rest();
    right_click_at(&mut w, 5.5, 4.25);
    let strip_rect = strip(&w).expect("the strip opens");
    let rows = menu_rows(&w);
    assert!(!strip_rect.intersects(rows), "{strip_rect:?} meets the menu {rows:?}");
    let window = w.ctx.content_rect();
    assert!(window.contains_rect(strip_rect), "the strip is inside the window: {strip_rect:?}");
    let cut = w.state().element("menu.CanvasCut").expect("the menu holds its rows").rect;
    assert!(cut.top() > strip_rect.bottom(), "and the menu is under the strip: {cut:?} {strip_rect:?}");
}

/// With the menu opened by the keyboard (Shift+F10) there is no strip, and none opens over another menu.
#[test]
fn shift_f10_opens_the_menu_and_no_strip() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    click_at(&mut w, 3.0, 5.0);
    key(&mut w, Key::F10, Modifiers::SHIFT);
    assert!(w.state().element("menu.CanvasCut").is_some(), "the menu is open");
    assert!(closed(&w), "and the strip is not");
}

// ---- the controls and their states ----------------------------------------------------------------------------------------

/// Align Text opened and Align Bottom chosen: one `format.text` with `valign` `bottom`, one undo step, and the strip is still open.
#[test]
fn align_text_sets_the_vertical_alignment_in_one_step() {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    let steps = undo_len(&w);
    press(&mut w, "ribbon.mini.MiniAlignText");
    w.rest();
    for row in ["TextAlignTop", "TextAlignMiddle", "TextAlignBottom", "AlignLeft", "AlignCenter", "AlignRight", "AlignJustify"] {
        assert!(w.state().element(&format!("menu.{row}")).is_some_and(|e| e.enabled), "{row} is a row of the menu");
    }
    press(&mut w, "menu.TextAlignBottom");
    w.rest();
    assert_eq!(look(&w, a).valign, VAlign::Bottom);
    assert_eq!(undo_len(&w), steps + 1);
    assert!(!closed(&w), "an alignment ends nothing: the strip stays");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Ellipse chosen from the strip's Drawing Tools is the tool in use, and the ribbon's Drawing Tools button shows it too; the strip closes, as a choice that starts a mode does.
#[test]
fn a_tool_chosen_in_the_strip_is_the_ribbons_last_tool() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    assert_eq!(w.state().drawing_tools_tool(), PenTool::Rectangle);
    press(&mut w, "ribbon.mini.DrawingToolsMenu.menu");
    w.rest();
    press(&mut w, "menu.EllipseTool");
    w.rest();
    assert_eq!(w.state().drawing_tools_tool(), PenTool::Ellipse);
    assert!(w.state().element("ribbon.Home.DrawingToolsMenu").is_some());
    assert!(w.get_all_by_role_and_label(Role::Button, "Ellipse").count() >= 1);
    assert!(closed(&w), "a drawing tool ends the strip's job");
}

/// The order buttons are greyed for a lone rectangle, live for one of two, greyed for both selected, and live for one of the only two members of a group.
#[test]
fn the_order_buttons_wait_for_a_shape_to_move_past() {
    let mut w = edit_window(WIDE);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    right_click_at(&mut w, 3.0, 5.0);
    assert!(ORDER.iter().all(|part| !live(&w, part)), "one rectangle alone on its page");
    key(&mut w, Key::Escape, Modifiers::NONE);
    drag_tile_to(&mut w, "Rectangle", 7.0, 5.0);
    right_click_at(&mut w, 3.0, 5.0);
    assert!(ORDER.iter().all(|part| live(&w, part)), "a second rectangle is on the page");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "edit.selectAll", json!({}));
    right_click_at(&mut w, 3.0, 5.0);
    assert!(ORDER.iter().all(|part| !live(&w, part)), "both are selected: a rule that counts the page's shapes fails here");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let ids = shape_ids(&w);
    run_command(&mut w, "arrange.group", json!({}));
    let members = shape_ids(&w);
    assert_eq!(members.len(), 1, "one group: {ids:?}");
    let inside =
        w.state().session().document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().children.iter().map(|s| s.id).collect::<Vec<_>>();
    assert_eq!(inside.len(), 2);
    w.state_mut().select(&[inside[0]]);
    w.rest();
    right_click_at(&mut w, 3.0, 5.0);
    assert!(ORDER.iter().all(|part| live(&w, part)), "the members of a group are beside each other");
}

/// On a blank part of the page with one rectangle and nothing selected, Change Shape, Format Painter, Bring to Front and Send to Back are greyed and the other nine are live; Bold
/// pressed there is what the next rectangle takes.
#[test]
fn on_a_blank_part_of_the_page_four_controls_are_greyed_and_bold_is_the_next_shapes() {
    let mut w = edit_window(WIDE);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    let a = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": []}));
    right_click_at(&mut w, 5.0, 2.0);
    for id in ["ReplaceShape", "FormatPainter"] {
        assert!(!live(&w, id), "{id} waits for a shape");
    }
    assert!(ORDER.iter().all(|part| !live(&w, part)));
    for id in
        ["DrawingToolsMenu", "FontSizeIncrease", "FontSizeDecrease", "Bold", "Italic", "ConnectorTool", "MiniAlignText", "MiniStyles", "MiniAlign"]
    {
        assert!(live(&w, id), "{id} is live on a blank part of the page");
    }
    press(&mut w, "ribbon.mini.Bold");
    w.rest();
    assert!(!look(&w, a).bold, "the first rectangle is unchanged");
    run_command(&mut w, "tool.rectangle", json!({}));
    crate::edit::text::editing::drag_with(&mut w, (6.0, 2.0), (8.0, 3.0), Modifiers::NONE);
    let made = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "shape.set_text", json!({"id": made, "text": "A"}));
    assert!(look(&w, made).bold, "the rectangle drawn next takes Bold");
    assert_eq!(w.state().ui_panics(), 0);
}

/// For a connector the strip keeps its thirteen places, with Change Shape live; nothing is left out.
#[test]
fn a_connector_keeps_all_thirteen_places() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    let ids = shape_ids(&w);
    run_command(&mut w, "connector.add", json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}}));
    let connector = *shape_ids(&w).last().unwrap();
    w.state_mut().select(&[connector]);
    w.rest();
    right_click_at(&mut w, 5.0, 5.0);
    for id in STRIP {
        assert!(w.state().element(&format!("ribbon.mini.{id}")).is_some(), "{id} is in the strip of a connector");
    }
    assert!(live(&w, "ReplaceShape"), "Change Shape opens the ribbon's gallery for a connector");
}

// ---- opening, pressing and closing -------------------------------------------------------------------------------------------------

/// With the strip and the menu open and Bold pressed in the strip, the menu closes, the strip stays and the shape is bold; Increase Font Size twice makes two steps and the strip
/// stays; Escape closes it.
#[test]
fn a_press_on_the_strip_closes_the_menu_and_leaves_the_strip_until_escape() {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    assert!(w.state().element("menu.CanvasCut").is_some());
    let before = look(&w, a);
    press(&mut w, "ribbon.mini.Bold");
    w.rest();
    assert!(w.state().element("menu.CanvasCut").is_none(), "the menu is gone");
    assert!(!closed(&w), "the strip stays");
    assert!(look(&w, a).bold && !before.bold);
    let steps = undo_len(&w);
    press(&mut w, "ribbon.mini.FontSizeIncrease");
    w.rest();
    press(&mut w, "ribbon.mini.FontSizeIncrease");
    w.rest();
    assert_eq!(undo_len(&w), steps + 2);
    assert!(look(&w, a).size > before.size);
    assert!(!closed(&w));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(closed(&w), "Escape closes the strip");
    assert_eq!(w.state().selection(), [a], "and keeps the selection, which the strip's Escape took no part in");
}

/// The strip closes with the menu when a row of the menu is chosen, on Escape, and on a press outside both.
#[test]
fn the_strip_closes_with_the_menu_on_a_row_on_escape_and_on_a_press_outside() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(closed(&w) && w.state().element("menu.CanvasCut").is_none(), "Escape closes both");
    right_click_at(&mut w, 3.0, 5.0);
    press(&mut w, "menu.CanvasCopy");
    w.rest();
    assert!(closed(&w), "a row of the menu chosen");
    right_click_at(&mut w, 3.0, 5.0);
    click_page(&mut w, 9.0, 2.0);
    w.rest();
    assert!(closed(&w), "a press on the page outside both");
    // A second right click closes the first strip and opens a new one.
    right_click_at(&mut w, 3.0, 5.0);
    let first = strip(&w).unwrap();
    right_click_at(&mut w, 7.0, 5.0);
    let second = strip(&w).expect("a new strip");
    assert!(w.state().element("menu.CanvasCut").is_some(), "with a new menu");
    assert!(second.left() > first.left(), "both at the place of the second click: {first:?} {second:?}");
}

/// Once the menu is gone the strip closes when the selection changes by another route or the page is zoomed.
#[test]
fn once_the_menu_is_gone_the_strip_closes_when_the_selection_or_the_view_changes() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    press(&mut w, "ribbon.mini.Italic");
    w.rest();
    assert!(!closed(&w));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert!(closed(&w), "the selection changed by another route");
    right_click_at(&mut w, 3.0, 5.0);
    press(&mut w, "ribbon.mini.Italic");
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 150}));
    assert!(closed(&w), "the page was zoomed");
    // Another window of the drawing shows the same page with nothing selected, at the same zoom: the strip is the old window's.
    run_command(&mut w, "edit.select", json!({"ids": []}));
    right_click_at(&mut w, 5.0, 2.0);
    press(&mut w, "ribbon.mini.Italic");
    w.rest();
    assert!(!closed(&w));
    run_command(&mut w, "window.newView", json!({}));
    assert!(closed(&w), "another window came to the front");
}

/// A right click on a page tab opens no strip.
#[test]
fn a_right_click_on_a_page_tab_opens_no_strip() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    let tab = w
        .state()
        .elements()
        .iter()
        .find(|e| e.name.starts_with("page-tab.") && e.name != "page-tab.rename")
        .map(|e| e.rect.center())
        .expect("a page tab is drawn");
    right_click(&mut w, tab);
    assert!(closed(&w), "a page tab's menu has no strip");
}

/// A choice that starts a mode closes the strip: the Connector tool and the Format Painter.
#[test]
fn the_connector_tool_and_the_format_painter_close_the_strip() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    press(&mut w, "ribbon.mini.ConnectorTool");
    w.rest();
    assert!(closed(&w), "the Connector tool");
    run_command(&mut w, "tool.pointer", json!({}));
    right_click_at(&mut w, 3.0, 5.0);
    press(&mut w, "ribbon.mini.FormatPainter");
    w.rest();
    assert!(closed(&w), "the Format Painter");
}

// ---- the keyboard ------------------------------------------------------------------------------------------------------------------

/// Tab from the menu puts the focus on Drawing Tools; Right and Down move between controls; Shift+Tab from the first control goes back to the menu; Escape closes both.
#[test]
fn tab_goes_from_the_menu_to_drawing_tools_and_back_and_the_arrow_keys_move_between_controls() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    key(&mut w, Key::Tab, Modifiers::NONE);
    let focused = |w: &Window, label: &str| focused_name(w).as_deref() == Some(label);
    assert!(focused(&w, "Rectangle"), "the focus is on Drawing Tools, whose own part is the Rectangle");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(focused(&w, "Increase Font Size"));
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert!(focused(&w, "Align Text"), "Down crosses to the nearest control of the other band");
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert!(focused(&w, "Increase Font Size"));
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert!(focused(&w, "Rectangle"), "Shift+Tab goes back along the strip");
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert!(!focused(&w, "Rectangle") && !focused(&w, "Increase Font Size"), "past the first control it leaves the strip for the menu");
    assert!(!closed(&w) && w.state().element("menu.CanvasCut").is_some(), "both stay open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(closed(&w) && w.state().element("menu.CanvasCut").is_none(), "Escape closes both");
}

/// Down on a control with a menu opens the menu under it, and Enter or Space presses the control that has the focus.
#[test]
fn down_opens_a_controls_menu_and_enter_presses_it() {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    for _ in 0..4 {
        key(&mut w, Key::Tab, Modifiers::NONE);
    }
    let focused = |w: &Window, label: &str| focused_name(w).as_deref() == Some(label);
    assert!(focused(&w, "Bold"), "the fourth Tab reaches Bold");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(look(&w, a).bold, "Enter presses it");
    assert!(w.state().element("menu.CanvasCut").is_none() && !closed(&w), "and a press closes the menu and leaves the strip");
    for _ in 0..6 {
        key(&mut w, Key::Tab, Modifiers::NONE);
    }
    assert!(focused(&w, "Align Text"), "Tab runs on in reading order");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert!(w.state().element("menu.TextAlignTop").is_some(), "Down opens its menu");
}

/// And the drawing's keys: once the menu is gone the arrow keys still move the shape and leave the strip; a text box that opens takes it away.
#[test]
fn with_the_menu_gone_the_arrows_still_move_the_shape_and_a_text_box_closes_the_strip() {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    press(&mut w, "ribbon.mini.Italic");
    w.rest();
    let before = frame_of(&w, a);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(frame_of(&w, a).0 > before.0, "the arrow moves the shape");
    assert!(!closed(&w), "and the strip stays: the selection and the view are as they were");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().edited_text_shape() == Some(a) && closed(&w), "a text box closes it");
}

// ---- pictures ---------------------------------------------------------------------------------------------------------------------------------

/// Pictures of the strip, written to the folder `MINI_TOOLBAR_DUMP` names, for a person to look at: one shape, several, a connector, a blank page, near each edge, in each theme.
#[test]
#[ignore = "writes pictures of the mini toolbar to MINI_TOOLBAR_DUMP, for a person to look at"]
fn a_look_at_the_mini_toolbar() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("MINI_TOOLBAR_DUMP").expect("MINI_TOOLBAR_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = egui_kittest::Harness::builder().with_size(WIDE).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        two_rectangles(&mut w);
        let ids = shape_ids(&w);
        let esc = |w: &mut Window| key(w, Key::Escape, Modifiers::NONE);
        right_click_at(&mut w, 3.0, 5.0);
        shot(&w, "1-one-shape");
        press(&mut w, "ribbon.mini.MiniAlignText");
        w.rest();
        shot(&w, "2-align-text-open");
        esc(&mut w);
        esc(&mut w);
        run_command(&mut w, "edit.selectAll", json!({}));
        right_click_at(&mut w, 3.0, 5.0);
        shot(&w, "3-several-shapes");
        esc(&mut w);
        run_command(&mut w, "connector.add", json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}}));
        let connector = *shape_ids(&w).last().unwrap();
        w.state_mut().select(&[connector]);
        w.rest();
        right_click_at(&mut w, 5.0, 5.0);
        shot(&w, "4-connector");
        esc(&mut w);
        run_command(&mut w, "edit.select", json!({"ids": []}));
        right_click_at(&mut w, 5.0, 2.0);
        shot(&w, "5-blank-page");
        esc(&mut w);
        for (name, x, y) in [("right", 1262.0, 400.0), ("left", 292.0, 400.0), ("top", 700.0, 196.0), ("bottom", 700.0, 832.0)] {
            right_click(&mut w, Pos2::new(x, y));
            shot(&w, &format!("6-near-the-{name}-edge"));
            esc(&mut w);
        }
    }
}

// ---- the other windows' right-click menus (a second right click opens the menu again) ----------------------------

/// A point of the rectangle drawn for `name`: `across` and `down` are fractions of its width and height.
fn rect_point(w: &Window, name: &str, across: f32, down: f32) -> Pos2 {
    let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    Pos2::new(rect.left() + rect.width() * across, rect.top() + rect.height() * down)
}

/// A right click on the control `name`, at the point `across` and `down` gives of its rectangle.
fn right_click_in(w: &mut Window, name: &str, across: f32, down: f32) {
    let at = rect_point(w, name, across, down);
    right_click(w, at);
}

/// A page tab: the first right click opens its menu, and the second opens it again.
#[test]
fn a_second_right_click_on_a_page_tab_opens_the_menu_again() {
    let mut w = edit_window(WIDE);
    right_click_in(&mut w, "page-tab.1", 0.5, 0.15);
    assert!(w.state().element("page-menu.Rename").is_some(), "the first right click opens the page tab's menu");
    right_click_in(&mut w, "page-tab.1", 0.5, 0.85);
    assert!(w.state().element("page-menu.Rename").is_some(), "the second right click opens it again");
}

/// Drawing Explorer: the first right click opens the row's menu, and the second opens it again.
#[test]
fn a_second_right_click_in_the_drawing_explorer_opens_the_menu_again() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "window.pane", json!({"pane": "drawing_explorer", "shown": true}));
    right_click_in(&mut w, "explorer.drawing", 0.5, 0.85);
    assert!(w.state().element("explorer.menu.sheet").is_some(), "the first right click opens the drawing row's menu");
    right_click_in(&mut w, "explorer.drawing", 0.5, 0.15);
    assert!(w.state().element("explorer.menu.sheet").is_some(), "the second right click opens it again");
}

/// Issues pane: the first right click opens the row's menu, and the second opens it again.
#[test]
fn a_second_right_click_in_the_issues_pane_opens_the_menu_again() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let page = w.state().session().document().unwrap().first_foreground_page().expect("a page").id;
    let drop = |w: &mut Window, master: &str, x: f64, y: f64| -> u32 {
        let answer = w
            .state_mut()
            .execute("shape.drop", &json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": y}))
            .unwrap_or_else(|e| panic!("`shape.drop` failed: {e}"));
        w.rest();
        u32::try_from(answer["id"].as_u64().expect("an id")).unwrap()
    };
    let start = drop(&mut w, "Start/End", 2.0, 6.0);
    let process = drop(&mut w, "Process", 2.0, 4.0);
    run_command(&mut w, "connector.add", json!({"page": page, "from": {"id": start}, "to": {"id": process}, "context": "tool"}));
    run_command(&mut w, "connector.add", json!({"page": page, "from": {"id": process}, "to": {"x": 5.0, "y": 1.0}, "context": "tool"}));
    run_command(&mut w, "window.checkDiagram", json!({}));
    let issue = w.state().window_state()["issues"]["issues"][0]["id"].as_u64().expect("an issue id");
    let row = format!("issues.row.{issue}");
    right_click_in(&mut w, &row, 0.5, 0.85);
    assert!(w.state().element("issues.menu.arrange.category").is_some(), "the first right click opens the issue row's menu");
    right_click_in(&mut w, &row, 0.5, 0.15);
    assert!(w.state().element("issues.menu.arrange.category").is_some(), "the second right click opens it again");
}

/// Shape Data pane: the first right click opens the pane's menu, and the second opens it again.
#[test]
fn a_second_right_click_in_the_shape_data_pane_opens_the_menu_again() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    let define = w.state().element("pane.shape_data.define").expect("the Define Shape Data button is drawn").rect;
    let first = Pos2::new(define.center().x, define.bottom() + 30.0);
    let second = Pos2::new(define.center().x, define.bottom() + 150.0);
    right_click(&mut w, first);
    assert!(w.state().element("pane.shape_data.menu.sets").is_some(), "the first right click opens the Shape Data pane's menu");
    right_click(&mut w, second);
    assert!(w.state().element("pane.shape_data.menu.sets").is_some(), "the second right click opens it again");
}

/// Shapes window's tile menu: the first right click opens it, and the second opens it again.
#[test]
fn a_second_right_click_on_a_shape_tile_opens_the_menu_again() {
    let mut w = edit_window(WIDE);
    right_click_in(&mut w, "shapes.tile.Rectangle", 0.5, 0.85);
    assert!(w.state().element("shapes.tileMenu.copy").is_some(), "the first right click opens the tile's menu");
    right_click_in(&mut w, "shapes.tile.Rectangle", 0.5, 0.15);
    assert!(w.state().element("shapes.tileMenu.copy").is_some(), "the second right click opens it again");
}

/// Shapes window's title menu: the first right click opens it, and the second opens it again.
#[test]
fn a_second_right_click_on_a_stencil_title_opens_the_menu_again() {
    let mut w = edit_window(WIDE);
    right_click_in(&mut w, "shapes.stencil.Basic Shapes", 0.5, 0.85);
    assert!(w.state().element("shapes.titleMenu.reset").is_some(), "the first right click opens the title's menu");
    right_click_in(&mut w, "shapes.stencil.Basic Shapes", 0.5, 0.15);
    assert!(w.state().element("shapes.titleMenu.reset").is_some(), "the second right click opens it again");
}
