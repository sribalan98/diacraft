//! Several views of one drawing in the window: the set of views, the row of tabs, New Window, Switch Windows and the keys that switch (the rules VIEWSET, VIEWNAME, VIEWCMD, VIEWKEY).
//! The commands are run as a program would and the keys and the pointer are given to egui as a person's are; what is checked is the state the window answers with and the
//! controls it drew.

use diacraft_engine::draw::text_view;
use egui::accesskit::{Role, Toggled};
use egui::os::OperatingSystem;
use egui::{Event, Key, KeyboardShortcut, Modifiers, PointerButton, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, edit_window, frame_of, hold, key, type_text};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::ribbon::keytips::{WIDE, alt_tap, linux_window, typed};
use crate::support::{Rest, Window, click, drawing_window, elements_named, input, move_to, press, run_command};

const SIZE: [f32; 2] = [900.0, 600.0];

fn state(w: &Window) -> Value {
    w.state().window_state()
}

fn views(w: &Window) -> Value {
    state(w)["views"].clone()
}

/// The names of the views in the order they were opened.
fn titles(w: &Window) -> Vec<String> {
    views(w)["list"].as_array().unwrap().iter().map(|v| v["title"].as_str().unwrap().to_owned()).collect()
}

/// The ids of the views in the order they were opened.
fn ids(w: &Window) -> Vec<u64> {
    views(w)["list"].as_array().unwrap().iter().map(|v| v["view"].as_u64().unwrap()).collect()
}

fn active(w: &Window) -> u64 {
    views(w)["active"].as_u64().unwrap()
}

/// The entry of the view `id` in the state's list.
fn entry(w: &Window, id: u64) -> Value {
    views(w)["list"].as_array().unwrap().iter().find(|v| v["view"] == id).cloned().unwrap_or_else(|| panic!("no view {id}"))
}

fn open(w: &mut Window) {
    run_command(w, "window.newView", json!({}));
}

fn show(w: &mut Window, view: u64) {
    run_command(w, "window.showView", json!({"view": view}));
}

fn page_ids(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().pages.iter().map(|p| p.id).collect()
}

/// Drops a rectangle on `page` at (x, y) and gives its `ID`.
fn drop_on(w: &mut Window, page: u32, x: f64, y: f64) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn shapes_on(w: &Window, page: u32) -> usize {
    w.state().session().document().unwrap().page(page).unwrap().shapes.len()
}

fn selection(w: &Window) -> Vec<u32> {
    w.state().selection().to_vec()
}

/// A drawing of two pages, each with shapes: the second page's id, and the rectangles dropped on the first page and on the second.
fn two_pages(w: &mut Window) -> (u32, Vec<u32>, Vec<u32>) {
    run_command(w, "page.add", json!({}));
    let pages = page_ids(w);
    let first = vec![drop_on(w, pages[0], 3.0, 3.0), drop_on(w, pages[0], 6.0, 5.0)];
    let second = vec![drop_on(w, pages[1], 3.0, 3.0), drop_on(w, pages[1], 7.0, 5.0)];
    (pages[1], first, second)
}

/// V-A1: a drawing has one view and no row of tabs, and its title is its name. New Window opens a second view on the same page at the same zoom, in front, named with a number: the
/// row of tabs shows both and the program window's title names the second. It is no change of the drawing.
#[test]
fn new_window_opens_a_second_view_on_the_same_page_at_the_same_zoom() {
    let mut w = drawing_window(SIZE);
    let name = w.state().display_name();
    assert_eq!(w.state().window_title(), format!("{name} - DiaCraft"));
    assert_eq!(titles(&w), std::slice::from_ref(&name));
    assert!(w.state().element("view-tab.1").is_none(), "one view shows no row of tabs");
    let page = state(&w)["page"].clone();
    let (revision, steps) = (w.state().session().revision(), undo_steps(&w));
    open(&mut w);
    assert_eq!(titles(&w), [format!("{name}:1"), format!("{name}:2")]);
    assert_eq!(ids(&w), [1, 2]);
    assert_eq!(active(&w), 2, "the new view is in front");
    for view in [1, 2] {
        let e = entry(&w, view);
        assert_eq!(e["page"], page, "view {view} is on the page that was on view");
        assert_eq!(e["document"], "drawing");
    }
    // The row of tabs takes some of the drawing area, and a page fitted to it follows: what counts is that both views have the same zoom.
    assert_eq!(entry(&w, 1)["zoomPercent"], entry(&w, 2)["zoomPercent"], "the second view is at the first one's zoom");
    assert_eq!(entry(&w, 2)["shown"], true);
    assert_eq!(entry(&w, 1)["shown"], false);
    assert_eq!(w.state().window_title(), format!("{name}:2 - DiaCraft"));
    assert!(w.state().element("view-tab.1").is_some() && w.state().element("view-tab.2").is_some(), "the row of tabs shows both");
    assert!(w.state().element("view-tab.1.close").is_some() && w.state().element("view-tab.2.close").is_some(), "each tab has its cross");
    assert_eq!(w.state().session().revision(), revision, "no change of the drawing");
    assert_eq!(undo_steps(&w), steps, "and no undo step");
    assert!(!w.state().is_dirty(), "and nothing unsaved");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The tabs are tabs of the accessibility tree, named by their views, the one in front marked, and each cross is a button that names its view.
#[test]
fn the_tabs_are_named_and_marked_for_assistive_technology() {
    let mut w = drawing_window(SIZE);
    let name = w.state().display_name();
    open(&mut w);
    let (second, first) = (format!("{name}:2"), format!("{name}:1"));
    let in_front = w.get_by_role_and_label(Role::Tab, &second);
    assert_eq!(in_front.accesskit_node().toggled(), Some(Toggled::True));
    let behind = w.get_by_role_and_label(Role::Tab, &first);
    assert_eq!(behind.accesskit_node().toggled(), Some(Toggled::False));
    w.get_by_role_and_label(Role::Button, &format!("Close {name}:1"));
    w.get_by_role_and_label(Role::Button, &format!("Close {name}:2"));
}

/// A press on a tab shows its view, and a press on its cross closes it.
#[test]
fn a_press_on_a_tab_shows_its_view_and_a_press_on_its_cross_closes_it() {
    let mut w = drawing_window(SIZE);
    open(&mut w);
    open(&mut w);
    assert_eq!(active(&w), 3);
    press(&mut w, "view-tab.1");
    w.rest();
    assert_eq!(active(&w), 1);
    press(&mut w, "view-tab.2.close");
    w.rest();
    assert_eq!(ids(&w), [1, 3], "the cross closed the view");
    assert_eq!(active(&w), 1, "and the view in front stayed in front");
    press(&mut w, "view-tab.1.close");
    w.rest();
    assert_eq!(ids(&w), [3]);
    assert_eq!(active(&w), 3, "the view that was in front before comes to the front");
    assert!(w.state().element("view-tab.3").is_none(), "one view left: no row of tabs");
    assert_eq!(w.state().ui_panics(), 0);
}

/// V-A2: an edit made in one view shows in the other, Undo is the drawing's, and both names carry the star of a drawing with changes that are not saved.
#[test]
fn an_edit_in_one_view_is_in_the_other_and_undo_is_the_drawings() {
    let mut w = drawing_window(SIZE);
    let page = page_ids(&w)[0];
    open(&mut w);
    let steps = undo_steps(&w);
    drop_on(&mut w, page, 4.0, 4.0);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    show(&mut w, 1);
    assert_eq!(shapes_on(&w, page), 1, "the shape is in the drawing both views show");
    assert!(titles(&w).iter().all(|t| t.starts_with('*')), "the star stands in both names: {:?}", titles(&w));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(shapes_on(&w, page), 0);
    show(&mut w, 2);
    assert_eq!(shapes_on(&w, page), 0, "the other view lost it too");
    assert_eq!(undo_steps(&w), steps);
}

/// V-A3: each view keeps its page, zoom, middle and selection through any number of switches.
#[test]
fn each_view_keeps_its_page_zoom_middle_and_selection() {
    let mut w = drawing_window(SIZE);
    let (second, first_shapes, second_shapes) = two_pages(&mut w);
    let first = page_ids(&w)[0];
    run_command(&mut w, "page.select", json!({"id": first}));
    run_command(&mut w, "view.zoom", json!({"percent": 150}));
    run_command(&mut w, "view.pan", json!({"dx": 40.0, "dy": 25.0}));
    run_command(&mut w, "edit.select", json!({"ids": [first_shapes[0]]}));
    open(&mut w);
    run_command(&mut w, "page.select", json!({"id": second}));
    run_command(&mut w, "view.zoom", json!({"percent": 50}));
    run_command(&mut w, "edit.select", json!({"ids": second_shapes}));
    let seen = |w: &Window| (state(w)["page"].clone(), state(w)["zoomPercent"].clone(), state(w)["pageRect"].clone(), selection(w));
    let two = seen(&w);
    assert_eq!(two.0, json!(second));
    assert_eq!(two.3, second_shapes);
    show(&mut w, 1);
    let one = seen(&w);
    assert_eq!(one.0, json!(first));
    assert_eq!(one.1, json!(150.0));
    assert_eq!(one.3, vec![first_shapes[0]]);
    for _ in 0..3 {
        show(&mut w, 2);
        assert_eq!(seen(&w), two, "view 2 is as it was");
        show(&mut w, 1);
        assert_eq!(seen(&w), one, "view 1 is as it was");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// V-A4: text typed in a shape's box is sent as one undo step when another view is shown, and the box closes.
#[test]
fn showing_another_view_sends_the_text_being_typed_as_one_step() {
    let mut w = drawing_window(SIZE);
    let page = page_ids(&w)[0];
    let shape = drop_on(&mut w, page, 4.0, 4.0);
    open(&mut w);
    show(&mut w, 1);
    run_command(&mut w, "window.editText", json!({"id": shape}));
    type_text(&mut w, "abc");
    assert_eq!(state(&w)["editingText"], true);
    let steps = undo_steps(&w);
    key(&mut w, Key::F6, ctrl());
    assert_eq!(active(&w), 2, "Ctrl+F6 shows the other view");
    assert_eq!(state(&w)["editingText"], false, "the box is closed");
    assert_eq!(undo_steps(&w), steps + 1, "the text went as one step");
    let text = text_view(w.state().session().document().unwrap(), page, shape).unwrap().chars;
    assert_eq!(text, "abc");
}

/// V-A5: the tool and the Format Painter belong to the window: on in one view, on in the next.
#[test]
fn the_tool_and_the_format_painter_stay_on_when_another_view_is_shown() {
    let mut w = drawing_window(SIZE);
    let page = page_ids(&w)[0];
    let shape = drop_on(&mut w, page, 4.0, 4.0);
    open(&mut w);
    show(&mut w, 1);
    run_command(&mut w, "tool.rectangle", json!({}));
    assert_eq!(state(&w)["tool"], "rectangle");
    show(&mut w, 2);
    assert_eq!(state(&w)["tool"], "rectangle", "the Rectangle tool is on in the other view");
    run_command(&mut w, "tool.pointer", json!({}));
    show(&mut w, 1);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    run_command(&mut w, "format.painter", json!({"on": true}));
    assert!(!state(&w)["formatPainter"].is_null());
    show(&mut w, 2);
    assert!(!state(&w)["formatPainter"].is_null(), "the Format Painter is on in the other view");
    show(&mut w, 1);
    assert!(!state(&w)["formatPainter"].is_null(), "and still on when the first is shown again");
}

/// V-A6: the drawing's only view cannot be closed, a ninth view is refused, and a view that is not there is refused, each in words that say why. A refusal changes nothing.
#[test]
fn the_limits_of_the_views_are_refused_in_words() {
    let mut w = drawing_window(SIZE);
    let name = w.state().display_name();
    open(&mut w);
    run_command(&mut w, "window.closeView", json!({"view": 1}));
    assert_eq!(titles(&w), std::slice::from_ref(&name), "closing :1 leaves one view named as the drawing");
    assert!(w.state().element("view-tab.2").is_none(), "with no row of tabs");
    let only = w.state_mut().execute("window.closeView", &json!({})).unwrap_err().to_string();
    assert!(only.contains("This is the drawing's only window, and it stays open."), "{only}");
    assert_eq!(ids(&w).len(), 1);
    for _ in 1..8 {
        open(&mut w);
    }
    assert_eq!(ids(&w).len(), 8);
    let ninth = w.state_mut().execute("window.newView", &json!({})).unwrap_err().to_string();
    assert!(ninth.contains("8 windows of this drawing are open, and that is the most: close one first."), "{ninth}");
    assert_eq!(ids(&w).len(), 8, "the refusal changed nothing");
    let none = w.state_mut().execute("window.showView", &json!({"view": 99})).unwrap_err().to_string();
    assert!(none.contains("No window 99 is open: the window's state lists them under views."), "{none}");
    let none = w.state_mut().execute("window.closeView", &json!({"view": 99})).unwrap_err().to_string();
    assert!(none.contains("No window 99 is open"), "{none}");
    assert!(w.state_mut().execute("window.showView", &json!({})).is_err(), "a view must be named");
    assert!(w.state_mut().execute("window.showView", &json!({"view": "two"})).is_err(), "and by a whole number");
    assert_eq!(w.state().ui_panics(), 0);
}

/// V-A7: a view takes the lowest number that no view of the drawing has, and an id that no view has had.
#[test]
fn a_new_view_takes_the_lowest_free_number_and_a_new_id() {
    let mut w = drawing_window(SIZE);
    let name = w.state().display_name();
    open(&mut w);
    open(&mut w);
    run_command(&mut w, "window.closeView", json!({"view": 1}));
    open(&mut w);
    assert_eq!(ids(&w), [2, 3, 4], "the new view's id is 4");
    assert_eq!(titles(&w), [format!("{name}:2"), format!("{name}:3"), format!("{name}:1")], "and its number is 1");
    assert_eq!(entry(&w, 4)["number"], 1);
}

/// V-A8: Ctrl+F6 and Ctrl+Tab go to the next view and wrap round, and with Shift the other way. A Mac binds Command+F6 and neither Ctrl+Tab nor Ctrl+F6. A browser's tab keeps Ctrl+Tab.
#[test]
fn the_keys_step_through_the_views_in_the_order_they_were_opened() {
    let mut w = drawing_window(SIZE);
    open(&mut w);
    open(&mut w);
    show(&mut w, 1);
    let mut seen = Vec::new();
    for _ in 0..3 {
        key(&mut w, Key::F6, ctrl());
        seen.push(active(&w));
    }
    key(&mut w, Key::Tab, ctrl());
    seen.push(active(&w));
    assert_eq!(seen, [2, 3, 1, 2], "Ctrl+F6 three times, then Ctrl+Tab");
    key(&mut w, Key::F6, ctrl_shift());
    assert_eq!(active(&w), 1);
    key(&mut w, Key::Tab, ctrl_shift());
    assert_eq!(active(&w), 3, "with Shift it goes back, and wraps round the other end");
    use diacraft_ui_egui::shortcuts::seams::bound_keys;
    use diacraft_ui_egui::shortcuts::{kept_by_browser, shortcut_of};
    let mac = |key: Key, shift: bool| KeyboardShortcut::new(if shift { Modifiers::COMMAND | Modifiers::SHIFT } else { Modifiers::COMMAND }, key);
    assert_eq!(shortcut_of(OperatingSystem::Mac, "window.nextView", false), Some(mac(Key::F6, false)));
    assert_eq!(shortcut_of(OperatingSystem::Mac, "window.previousView", false), Some(mac(Key::F6, true)));
    let bound = bound_keys(OperatingSystem::Mac, false);
    assert!(!bound.iter().any(|k| k.modifiers.ctrl && matches!(k.logical_key, Key::Tab | Key::F6)), "a Mac keeps Ctrl+Tab and Ctrl+F6 for itself");
    let linux = bound_keys(OperatingSystem::Nix, false);
    assert!(linux.iter().any(|k| k.logical_key == Key::Tab && k.modifiers.ctrl), "Ctrl+Tab is bound off a Mac");
    let ctrl_tab = KeyboardShortcut::new(Modifiers::CTRL, Key::Tab);
    let ctrl_f6 = KeyboardShortcut::new(Modifiers::CTRL, Key::F6);
    assert!(kept_by_browser(OperatingSystem::Nix, &ctrl_tab), "the browser keeps Ctrl+Tab in a tab");
    assert!(!kept_by_browser(OperatingSystem::Nix, &ctrl_f6), "and not Ctrl+F6");
    assert_eq!(w.state().ui_panics(), 0);
}

/// With one view the keys do nothing and say nothing, and they are quiet where the keyboard is another's: a dialog open, or the File view.
#[test]
fn the_keys_do_nothing_with_one_view() {
    let mut w = drawing_window(SIZE);
    key(&mut w, Key::F6, ctrl());
    key(&mut w, Key::Tab, ctrl());
    assert_eq!(ids(&w), [1]);
    assert!(w.state().window_state()["views"]["active"] == 1);
    assert!(w.state().command_enabled("window.nextView").is_err());
    assert!(w.state().command_enabled("window.previousView").is_err());
}

/// V-A9: the ribbon's Switch Windows lists the views in order with the one in front ticked and then Close Window; a click on a row shows its view; Alt, W, W, 1 does the same; the
/// status bar's menu lists the same rows. With one view Close Window is quiet.
#[test]
fn switch_windows_lists_the_views_in_the_ribbon_the_key_tips_and_the_status_bar() {
    let mut w = linux_window(WIDE);
    let name = w.state().display_name();
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    press(&mut w, "ribbon.View.WindowSwitchWindowsMenuWord");
    assert_eq!(elements_named(&w, "menu.WindowSwitchWindowsMenuWord.").len(), 1, "one view, one row");
    let close = w.state().element("menu.WindowCloseWindow").expect("Close Window is the last row").clone();
    assert!(!close.enabled, "with one view Close Window is quiet");
    key(&mut w, Key::Escape, Modifiers::NONE);
    open(&mut w);
    press(&mut w, "ribbon.View.WindowSwitchWindowsMenuWord");
    let rows = elements_named(&w, "menu.WindowSwitchWindowsMenuWord.");
    assert_eq!(rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["menu.WindowSwitchWindowsMenuWord.1", "menu.WindowSwitchWindowsMenuWord.2"]);
    assert!(rows[0].1.top() < rows[1].1.top(), "in the order the views were opened");
    let (second_name, first_name) = (format!("{name}:2"), format!("{name}:1"));
    let second = w.get_by_role_and_label(Role::CheckBox, &second_name);
    assert_eq!(second.accesskit_node().toggled(), Some(Toggled::True), "the view in front is ticked");
    let first = w.get_by_role_and_label(Role::CheckBox, &first_name);
    assert_eq!(first.accesskit_node().toggled(), Some(Toggled::False));
    assert!(w.state().element("menu.WindowCloseWindow").unwrap().enabled, "with two views Close Window works");
    assert!(w.state().element("menu.WindowCloseWindow").unwrap().rect.top() > rows[1].1.bottom(), "and is the last row");
    let at_first = rows[0].1.center();
    click(&mut w, at_first);
    w.rest();
    assert_eq!(active(&w), 1, "a click on the first row shows it");
    // Alt, W (the View tab), W (Switch Windows), 1: the first window.
    show(&mut w, 2);
    alt_tap(&mut w);
    typed(&mut w, Key::W, "w");
    typed(&mut w, Key::W, "w");
    assert!(w.state().element("keytip.1").is_some() && w.state().element("keytip.2").is_some(), "the rows are numbered");
    assert!(w.state().element("keytip.3").is_none());
    typed(&mut w, Key::Num1, "1");
    assert_eq!(active(&w), 1, "Alt, W, W, 1 shows the first window");
    // The status bar's menu has the same rows.
    press(&mut w, "status.switch_windows");
    let rows = elements_named(&w, "status.switch_windows.window.");
    assert_eq!(rows.len(), 2, "the status bar lists both views");
    assert!(w.state().element("status.close_window").unwrap().enabled);
    let at_second = rows[1].1.center();
    click(&mut w, at_second);
    w.rest();
    assert_eq!(active(&w), 2, "a click on a row of the status bar's menu shows its view");
    press(&mut w, "status.switch_windows");
    press(&mut w, "status.close_window");
    w.rest();
    assert_eq!(ids(&w), [1], "Close Window closes the view in front");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The Close Window row of the ribbon closes the view in front too.
#[test]
fn close_window_in_the_ribbon_closes_the_view_in_front() {
    let mut w = linux_window(WIDE);
    open(&mut w);
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    press(&mut w, "ribbon.View.WindowSwitchWindowsMenuWord");
    press(&mut w, "menu.WindowCloseWindow");
    w.rest();
    assert_eq!(ids(&w), [1]);
}

/// V-A10: two views show page 1 at 100 % scrolled differently, and the page grows on its left. Both keep what they show where it was: no shape jumps in the view that was not in front.
#[test]
fn a_page_that_grows_carries_the_middle_of_every_view_that_shows_it() {
    let mut w = drawing_window(SIZE);
    let page = page_ids(&w)[0];
    run_command(&mut w, "page.auto_size", json!({"on": true}));
    let (reference, mover) = (drop_on(&mut w, page, 6.0, 4.0), drop_on(&mut w, page, 5.0, 3.0));
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    open(&mut w);
    run_command(&mut w, "view.pan", json!({"dx": 60.0, "dy": 35.0}));
    show(&mut w, 1);
    let was = frame_of(&w, reference);
    let before = at(&w, was.0, was.1);
    show(&mut w, 2);
    run_command(&mut w, "shape.move", json!({"ids": [mover], "dx": -9.0, "dy": 0.0, "page": page}));
    let now = frame_of(&w, reference);
    assert!(now.0 > was.0 + 1.0, "the page grew on its left and carried the drawing: {was:?} {now:?}");
    show(&mut w, 1);
    let after = at(&w, now.0, now.1);
    assert!(
        (after.x - before.x).abs() < 0.5 && (after.y - before.y).abs() < 0.5,
        "the shape stayed where it was on the screen: {before:?} {after:?}"
    );
}

/// V-A11: a program adds a shape to a page the view in front does not show: what is selected in the view in front stays selected.
#[test]
fn a_program_adding_to_another_page_leaves_the_selection_of_the_view_in_front() {
    let mut w = drawing_window(SIZE);
    let (second, first_shapes, _) = two_pages(&mut w);
    let first = page_ids(&w)[0];
    run_command(&mut w, "page.select", json!({"id": second}));
    run_command(&mut w, "page.auto_size", json!({"on": true, "page": second}));
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "page.select", json!({"id": first}));
    run_command(&mut w, "edit.select", json!({"ids": [first_shapes[0]]}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": second, "x": 5.0, "y": 5.0}));
    assert_eq!(selection(&w), vec![first_shapes[0]], "the selection of page 1 is kept");
}

/// V-A12: a new drawing closes every view but one, which shows the first page, fitted, with the name of the new drawing.
#[test]
fn a_new_drawing_leaves_one_view() {
    let mut w = drawing_window(SIZE);
    open(&mut w);
    open(&mut w);
    assert_eq!(ids(&w).len(), 3);
    run_command(&mut w, "file.new", json!({}));
    assert_eq!(ids(&w).len(), 1);
    assert_eq!(titles(&w), ["Drawing2"]);
    assert_eq!(state(&w)["page"], json!(page_ids(&w)[0]));
    assert_eq!(w.state().window_title(), "Drawing2 - DiaCraft");
    assert!(w.state().element("view-tab.1").is_none());
    let (view, area) = w.state().shown_view().unwrap();
    assert!(view.fitted, "the page is fitted to the area {area:?}");
    open(&mut w);
    assert_eq!(titles(&w), ["Drawing2:1", "Drawing2:2"], "numbering starts again");
}

/// V-A14: a shape selected in one view and deleted in another is no longer selected there, and a page deleted in another view leaves the view on the first page.
#[test]
fn a_view_drops_what_the_drawing_lost_while_it_was_not_shown() {
    let mut w = drawing_window(SIZE);
    let (second, first_shapes, _) = two_pages(&mut w);
    let first = page_ids(&w)[0];
    run_command(&mut w, "page.select", json!({"id": first}));
    run_command(&mut w, "edit.select", json!({"ids": [first_shapes[0]]}));
    open(&mut w);
    run_command(&mut w, "shape.delete", json!({"ids": [first_shapes[0]]}));
    let answer = w.state_mut().execute("window.showView", &json!({"view": 1})).unwrap();
    assert_eq!(answer["selection"], json!([]), "the answer of the command has an empty selection");
    // The page this view shows is deleted in the other one.
    run_command(&mut w, "page.select", json!({"id": second}));
    show(&mut w, 2);
    run_command(&mut w, "page.delete", json!({"id": second}));
    show(&mut w, 1);
    assert_eq!(state(&w)["page"], json!(first), "the view whose page went is on the first page");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The window state has no `views` entry that is not there and the rows follow what the window holds: one view, the id 1, the arrangement `tabs`.
#[test]
fn the_state_of_a_window_with_one_view_lists_it() {
    let w = drawing_window(SIZE);
    let v = views(&w);
    assert_eq!(v["arrangement"], "tabs");
    assert_eq!(v["active"], 1);
    assert_eq!(v["list"].as_array().unwrap().len(), 1);
    let one = entry(&w, 1);
    assert_eq!((one["number"].clone(), one["shown"].clone(), one["document"].clone()), (json!(1), json!(true), json!("drawing")));
    assert_eq!(one["rect"].as_array().map(Vec::len), Some(4), "a shown view has its place");
}

/// A window on an 8 by 6 inch page on view whole, with a second view of it, and the first in front.
fn page_in_two_views() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.size", json!({"page": 1, "width": 8, "height": 6}));
    run_command(&mut w, "view.fitPage", json!({}));
    run_command(&mut w, "autoconnect.set", json!({"on": false}));
    open(&mut w);
    show(&mut w, 1);
    w
}

#[test]
fn a_page_edge_drag_is_over_when_another_window_comes_to_the_front() {
    let mut w = page_in_two_views();
    let before = w.state_mut().execute("page.setup", &json!({})).unwrap();
    let (start, end) = (at(&w, 8.0, 2.0), at(&w, 7.0, 2.0));
    move_to(&mut w, start);
    input(&mut w, Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::COMMAND });
    move_to(&mut w, end);
    w.step();
    assert!(w.state().element("canvas.resizePage").is_some(), "the drag is on");
    show(&mut w, 2);
    input(&mut w, Event::PointerButton { pos: end, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::COMMAND });
    w.rest();
    assert!(w.state().element("canvas.resizePage").is_none(), "the drag is over");
    assert_eq!(w.state_mut().execute("page.setup", &json!({})).unwrap(), before, "the page keeps its size");
}

#[test]
fn a_magnifier_drag_that_moves_the_page_is_taken_back_when_another_window_comes_to_the_front() {
    let mut w = page_in_two_views();
    let keys = Modifiers::COMMAND | Modifiers::SHIFT;
    let (start, end) = (pos2(700.0, 450.0), pos2(600.0, 400.0));
    let home = at(&w, 4.0, 3.0);
    for _ in 0..3 {
        move_to(&mut w, start);
    }
    hold(&mut w, keys);
    input(&mut w, Event::PointerButton { pos: start, button: PointerButton::Secondary, pressed: true, modifiers: keys });
    move_to(&mut w, end);
    w.step();
    assert_ne!(at(&w, 4.0, 3.0), home, "the page follows the pointer");
    show(&mut w, 2);
    input(&mut w, Event::PointerButton { pos: end, button: PointerButton::Secondary, pressed: false, modifiers: keys });
    hold(&mut w, Modifiers::NONE);
    w.rest();
    assert_eq!(at(&w, 4.0, 3.0), home, "the window in front keeps its own view of the page");
    show(&mut w, 1);
    w.rest();
    assert_eq!(at(&w, 4.0, 3.0), home, "and the first has its page back where it was");
}

/// A window of `size` points that paints its frames into `textures`, with frames a quarter of a second apart: a tab scrolled into view in a narrow row needs a few of them.
fn look_window(size: [f32; 2], textures: &crate::stencils::stencils::Textures) -> Window {
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
        .with_clock(diacraft_ui_egui::clock::Clock::manual())
        .with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline());
    let mut w = egui_kittest::Harness::builder().with_size(size).renderer(textures.clone()).build_eframe(|_| app);
    w.rest();
    w
}

/// Pictures of the row of tabs, written to the folder `VIEWS_SHOTS` names, for a person to look at: two views and eight views, in the light and the dark theme, in a window 900 points
/// wide and in one 390 points wide, and the Switch Windows menu. Not a test of anything.
#[test]
#[ignore = "writes pictures of the row of tabs to VIEWS_SHOTS, for a person to look at"]
fn a_look_at_the_row_of_tabs() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("VIEWS_SHOTS").expect("VIEWS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (width, height) in [(900.0_f32, 600.0_f32), (390.0, 700.0)] {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let mut w = look_window([width, height], &textures);
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            let page = page_ids(&w)[0];
            drop_on(&mut w, page, 3.0, 4.0);
            drop_on(&mut w, page, 7.0, 4.0);
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}-{theme}-{width}.png")), paint(w, &textures));
            shot(&w, "one-view");
            open(&mut w);
            shot(&w, "two-views");
            for _ in 0..6 {
                open(&mut w);
            }
            shot(&w, "eight-views");
            show(&mut w, 3);
            shot(&w, "eight-views-third-in-front");
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
    let textures = Textures::default();
    let mut w = look_window(WIDE, &textures);
    w.ctx.set_os(OperatingSystem::Nix);
    for _ in 0..3 {
        open(&mut w);
    }
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    press(&mut w, "ribbon.View.WindowSwitchWindowsMenuWord");
    save_png(&dir.join("switch-windows-menu.png"), paint(&w, &textures));
    key(&mut w, Key::Escape, Modifiers::NONE);
    press(&mut w, "status.switch_windows");
    save_png(&dir.join("switch-windows-status-bar.png"), paint(&w, &textures));
}
