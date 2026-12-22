//! The menu of an open text and its mini toolbar. The pointer and the keyboard are given to the
//! window as a person's would be, and what is checked is the menu, the strip, the box and the shape's text.

use std::sync::Arc;

use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::{Align, Rgb, look_of_range};
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, Rect, ViewportCommand};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use crate::edit::clipboard::clipboard_shapes::{Host, Shared, send, settle};
use crate::edit::text::editing::{at, click_at, edit_window, edit_window_with, key, type_text};
use crate::support::{Rest, Window, press, run_command};
use crate::window::mini_toolbar::mini_toolbar::{
    closed, focused_name, live, look, page_id, place_of, right_click, right_click_at, strip, two_rectangles, undo_len,
};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The text strip's controls in reading order, by id: the top band, then the bottom band.
const TEXT_STRIP: [&str; 15] = [
    "Font",
    "FontSize",
    "FontSizeIncrease",
    "FontSizeDecrease",
    "MiniBringForward",
    "MiniSendBackward",
    "Bold",
    "Italic",
    "AlignLeft",
    "AlignCenter",
    "AlignRight",
    "FontColorGallery",
    "FillColorGallery",
    "LineColorGallery",
    "FormatPainter",
];

/// The rows of the menu of an open text, in their order.
const ROWS: [&str; 9] =
    ["CanvasCut", "CanvasCopy", "CanvasPaste", "TextFont", "TextParagraph", "TextBullets", "TextInsertField", "TextRuler", "TextReconvert"];

/// A window with two rectangles, the first of which has its text "one two" open with "two" selected. → the window and the first rectangle.
fn words_selected() -> (Window, u32) {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    click_at(&mut w, 3.0, 5.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "one two");
    for _ in 0..3 {
        key(&mut w, Key::ArrowLeft, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text(), Some("one two"));
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "\"two\" is selected");
    (w, a)
}

/// A right click between the characters `index - 1` and `index` of the open text.
fn right_click_in_text(w: &mut Window, index: usize) {
    let caret = w.state().edited_text_caret_rect(index).expect("the box is drawn");
    right_click(w, caret.center());
}

fn menu_row(w: &Window, id: &str) -> (Rect, bool) {
    let row = w.state().element(&format!("menu.{id}")).unwrap_or_else(|| panic!("the menu has no row {id}"));
    (row.rect, row.enabled)
}

fn menu_open(w: &Window) -> bool {
    w.state().element("menu.TextFont").is_some()
}

/// The text the shape `id` holds, as sent.
fn text_of(w: &Window, id: u32) -> String {
    shown_text_view(w.state().session().document().unwrap(), page_id(w), id).unwrap().chars
}

/// Whether the characters `from..to` of shape `id` are italic, and bold.
fn styles(w: &Window, id: u32, from: usize, to: usize) -> (bool, bool) {
    let look = look_of_range(w.state().session().document().unwrap(), page_id(w), &[id], from, to).unwrap().look;
    (look.italic, look.bold)
}

/// A right click on selected words gives their menu, with its rows in order, and the strip; the box stays open with the words selected.
#[test]
fn a_right_click_on_selected_words_opens_their_menu_and_strip_and_keeps_them_selected() {
    let (mut w, _) = words_selected();
    right_click_in_text(&mut w, 5);
    assert!(menu_open(&w), "the menu of the text");
    assert!(w.state().element("menu.CanvasGridMenu").is_none() && w.state().element("menu.CanvasEditText").is_none(), "and no other menu");
    let tops: Vec<f32> = ROWS.iter().map(|id| menu_row(&w, id).0.top()).collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "the rows stand in order: {tops:?}");
    for id in ["CanvasCut", "CanvasCopy", "CanvasPaste", "TextFont", "TextParagraph", "TextBullets", "TextInsertField"] {
        assert!(menu_row(&w, id).1, "{id} is live");
    }
    for id in ["TextRuler", "TextReconvert"] {
        assert!(!menu_row(&w, id).1, "{id} has no command yet");
    }
    assert_eq!(w.state().edited_text(), Some("one two"), "the box stays open");
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "with the words selected");
    assert!(strip(&w).is_some(), "the strip opens with the menu");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The text strip's fifteen controls in two bands, over the menu; with the shape alone on its page the order buttons would wait, and here another rectangle stands beside it.
#[test]
fn the_text_strip_holds_fifteen_controls_in_two_bands() {
    let (mut w, _) = words_selected();
    right_click_in_text(&mut w, 5);
    let strip = strip(&w).expect("the strip");
    let rects: Vec<(&str, Rect)> = TEXT_STRIP.iter().map(|id| (*id, place_of(&w, id))).collect();
    let band = |top: bool| -> Vec<&str> {
        let mut row: Vec<&(&str, Rect)> = rects.iter().filter(|(_, r)| (r.center().y < strip.center().y) == top).collect();
        row.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
        row.into_iter().map(|(id, _)| *id).collect()
    };
    assert_eq!(band(true), &TEXT_STRIP[..6]);
    assert_eq!(band(false), &TEXT_STRIP[6..]);
    for (id, r) in &rects {
        assert!(strip.contains_rect(*r), "{id} is inside the strip");
    }
    assert!(
        w.state().element("ribbon.mini.ReplaceShape").is_none() && w.state().element("ribbon.mini.MiniStyles").is_none(),
        "no control of the shape strip"
    );
    assert!(strip.bottom() < menu_row(&w, "CanvasCut").0.top(), "above the menu");
    assert!(live(&w, "MiniBringForward") && live(&w, "MiniSendBackward"));
}

/// With the shape alone on its page Bring Forward and Send Backward are greyed, and the ribbon's two buttons are not.
#[test]
fn a_lone_shapes_order_buttons_wait_in_the_text_strip() {
    let mut w = edit_window(WIDE);
    crate::edit::text::editing::drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    click_at(&mut w, 4.0, 5.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "alone");
    right_click_in_text(&mut w, 2);
    assert!(!live(&w, "MiniBringForward") && !live(&w, "MiniSendBackward"));
    assert!(w.state().command_enabled("arrange.order").is_ok(), "the ribbon's are as they were");
}

/// Italic pressed in the strip makes the selected word italic and no other, keeps the box open with the word selected, and closes the menu.
#[test]
fn italic_from_the_strip_changes_the_selected_word_alone_and_keeps_it_selected() {
    let (mut w, a) = words_selected();
    right_click_in_text(&mut w, 5);
    press(&mut w, "ribbon.mini.Italic");
    w.rest();
    assert!(!menu_open(&w), "the menu closes");
    assert!(strip(&w).is_some(), "the strip stays");
    assert_eq!(text_of(&w, a), "one two");
    assert_eq!(styles(&w, a, 4, 7), (true, false), "\"two\" is italic");
    assert_eq!(styles(&w, a, 0, 3), (false, false), "\"one\" is upright");
    assert_eq!(w.state().edited_text(), Some("one two"), "the box is open");
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "and the word still selected");
    press(&mut w, "ribbon.mini.Bold");
    w.rest();
    assert_eq!(styles(&w, a, 4, 7), (true, true), "a second press follows");
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)));
}

/// With "two" selected, the left part of Fill fills the rectangle and changes no character.
#[test]
fn fills_left_part_fills_the_shape_and_changes_no_character() {
    let (mut w, a) = words_selected();
    let before = look(&w, a);
    right_click_in_text(&mut w, 5);
    press(&mut w, "ribbon.mini.FillColorGallery.main");
    w.rest();
    let after = look(&w, a);
    assert_eq!(after.fill, Rgb::parse("#ffff00"), "yellow, the colour it starts at");
    assert_ne!(after.fill, before.fill);
    assert_eq!(after.color, before.color);
    assert_eq!(styles(&w, a, 0, 7), (false, false));
    assert_eq!(text_of(&w, a), "one two");
    assert_eq!(w.state().edited_text(), Some("one two"));
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)));
}

/// The left parts start at red for the words and blue for the line; a pick from a button's own palette is what its left part gives from then, for another shape too, and the
/// ribbon's menu is not the strip's.
#[test]
fn the_left_parts_start_at_the_read_colours_and_give_what_the_palette_picked_last() {
    let (mut w, a) = words_selected();
    right_click_in_text(&mut w, 5);
    press(&mut w, "ribbon.mini.FontColorGallery.main");
    w.rest();
    let color =
        |w: &Window, id: u32, from, to| look_of_range(w.state().session().document().unwrap(), page_id(w), &[id], from, to).unwrap().look.color;
    assert_eq!(Some(color(&w, a, 4, 7)), Rgb::parse("#ff0000"), "\"two\" is red");
    assert_ne!(Some(color(&w, a, 0, 3)), Rgb::parse("#ff0000"), "\"one\" is not");
    press(&mut w, "ribbon.mini.LineColorGallery.main");
    w.rest();
    assert_eq!(look(&w, a).line, Rgb::parse("#0000ff"));
    press(&mut w, "ribbon.mini.FillColorGallery.menu");
    w.rest();
    let picked = crate::features::format::connector_fill::pick_swatch(&mut w, 2);
    assert_eq!(look(&w, a).fill, Rgb::parse(&picked));
    run_command(&mut w, "format.shape", json!({"fill": "#336699"}));
    assert_eq!(look(&w, a).fill, Rgb::parse("#336699"), "another route changes the shape");
    right_click_in_text(&mut w, 5);
    press(&mut w, "ribbon.mini.FillColorGallery.main");
    w.rest();
    assert_eq!(look(&w, a).fill, Rgb::parse(&picked), "the left part gives the colour picked from its palette");
}

/// The alignments act on the paragraphs of the words, the size on the words, and Fill on the shape; no character changes with Fill.
#[test]
fn the_strip_aligns_sizes_and_fills_as_the_rules_give() {
    let (mut w, a) = words_selected();
    let before = look(&w, a);
    right_click_in_text(&mut w, 5);
    press(&mut w, "ribbon.mini.AlignLeft");
    w.rest();
    assert_eq!(look(&w, a).align, Align::Left);
    press(&mut w, "ribbon.mini.FontSizeIncrease");
    w.rest();
    assert!(look_of_range(w.state().session().document().unwrap(), page_id(&w), &[a], 4, 7).unwrap().look.size > before.size);
    assert_eq!(look_of_range(w.state().session().document().unwrap(), page_id(&w), &[a], 0, 3).unwrap().look.size, before.size);
    // The palette of Fill, from its arrow: a swatch fills the shape and leaves the characters.
    let characters = text_of(&w, a);
    press(&mut w, "ribbon.mini.FillColorGallery.menu");
    w.rest();
    crate::features::format::connector_fill::pick_swatch(&mut w, 2);
    assert_ne!(look(&w, a).fill, before.fill, "the rectangle's fill changed");
    assert_eq!(text_of(&w, a), characters);
    assert_eq!(styles(&w, a, 0, 7), (false, false), "no character changed");
    assert_eq!(w.state().edited_text(), Some("one two"));
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)));
}

/// Bring Forward in the strip orders the shape whose text is open, and the box stays open with the same words selected.
#[test]
fn bring_forward_from_the_strip_orders_the_shape_and_keeps_the_box() {
    let (mut w, a) = words_selected();
    let order = |w: &Window| w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect::<Vec<u32>>();
    let before = order(&w);
    right_click_in_text(&mut w, 5);
    press(&mut w, "ribbon.mini.MiniBringForward");
    w.rest();
    assert_ne!(order(&w), before, "the rectangle moved up");
    assert_eq!(order(&w).last(), Some(&a));
    assert_eq!(text_of(&w, a), "one two", "what was typed was kept");
    assert_eq!(w.state().edited_text(), Some("one two"));
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)));
}

/// R11 of the context menus: Cut, Copy and Paste act on the words; Paste asks for the paste the box's own key gets.
#[test]
fn cut_copy_and_paste_of_the_menu_act_on_the_words() {
    let (mut w, _) = words_selected();
    right_click_in_text(&mut w, 5);
    press(&mut w, "menu.CanvasCut");
    w.step();
    w.rest();
    assert_eq!(w.state().edited_text(), Some("one "), "the selected word is cut");
    assert!(closed(&w) && !menu_open(&w), "a row chosen closes both");
    right_click_in_text(&mut w, 2);
    assert!(!menu_row(&w, "CanvasCut").1 && !menu_row(&w, "CanvasCopy").1, "with a caret Cut and Copy wait");
    let at = menu_row(&w, "CanvasPaste").0.center();
    let sent = crate::support::click(&mut w, at);
    assert!(sent.contains(&ViewportCommand::RequestPaste), "a paste is asked for: {sent:?}");
    w.rest();
    w.input_mut().events.push(Event::Paste("new ".to_owned()));
    w.step();
    w.rest();
    assert_eq!(w.state().edited_text(), Some("onnew e "), "at the caret the right click put there");
}

/// Paste in the menu of an open text is greyed while the system clipboard holds no text, and live when selected words are copied to it.
#[test]
fn paste_of_the_text_menu_is_greyed_while_the_clipboard_holds_no_text_and_live_with_text_copied() {
    let desk = Shared::default();
    let mut w = edit_window_with(WIDE, |app| app.with_system_clipboard(Box::new(Host(1, Arc::clone(&desk)))));
    let _ = two_rectangles(&mut w);
    click_at(&mut w, 3.0, 5.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "one two");
    for _ in 0..3 {
        key(&mut w, Key::ArrowLeft, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "\"two\" is selected");
    right_click_in_text(&mut w, 5);
    assert!(menu_open(&w), "the menu of the text");
    assert!(!menu_row(&w, "CanvasPaste").1, "Paste waits while the clipboard holds no text");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!menu_open(&w), "Escape closes the menu and leaves the box");
    let _ = send(&mut w, Event::Copy);
    settle(&mut w);
    assert!(desk.lock().unwrap().held.contains_key("text/plain;charset=utf-8"), "the selected word is on the clipboard");
    right_click_in_text(&mut w, 5);
    assert!(menu_open(&w), "the menu opens again");
    assert!(menu_row(&w, "CanvasPaste").1, "Paste is live with text on the clipboard");
}

/// Font..., Paragraph... and Bullets of the menu: the Text dialog opens on its page, and Bullets toggles the words' paragraph.
#[test]
fn the_menus_dialogs_and_bullets_work_on_the_open_text() {
    let (mut w, a) = words_selected();
    right_click_in_text(&mut w, 5);
    press(&mut w, "menu.TextFont");
    w.rest();
    assert_eq!(w.state().window_state()["textDialog"], json!("Font"), "the Text dialog on Font");
    key(&mut w, Key::Escape, Modifiers::NONE);
    right_click_in_text(&mut w, 5);
    press(&mut w, "menu.TextBullets");
    w.rest();
    let look = look_of_range(w.state().session().document().unwrap(), page_id(&w), &[a], 0, 7).unwrap().look;
    assert!(look.bullet != 0, "the paragraph has a bullet");
}

/// Shift+F10 gives the menu of the words and no strip; a right click elsewhere on the drawing gives that place's menu and no strip.
#[test]
fn the_keyboard_gives_the_menu_without_the_strip_and_another_place_gives_its_own_menu() {
    let (mut w, _) = words_selected();
    key(&mut w, Key::F10, Modifiers::SHIFT);
    w.rest();
    assert!(menu_open(&w), "the menu of the words");
    assert!(closed(&w), "without the strip");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!menu_open(&w));
    assert_eq!(w.state().edited_text(), Some("one two"), "Escape closed the menu and left the box");
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "with its words selected");
    right_click_at(&mut w, 9.0, 2.0);
    assert!(w.state().element("menu.CanvasGridMenu").is_some(), "the blank page's menu");
    assert!(!menu_open(&w) && closed(&w));
}

/// Escape closes the strip and leaves the box; a press in the text closes the strip; a second right click opens a new menu and strip.
#[test]
fn the_strip_closes_on_escape_and_on_a_press_in_the_text_and_a_second_right_click_opens_both_anew() {
    let (mut w, _) = words_selected();
    right_click_in_text(&mut w, 5);
    press(&mut w, "ribbon.mini.Italic");
    w.rest();
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(closed(&w), "Escape closes the strip");
    assert_eq!(w.state().edited_text(), Some("one two"), "and leaves the box");
    right_click_in_text(&mut w, 5);
    let caret = w.state().edited_text_caret_rect(1).unwrap();
    crate::support::click(&mut w, caret.center());
    w.rest();
    assert!(closed(&w) && !menu_open(&w), "a press in the text");
    assert!(w.state().edited_text().is_some());
    // The second click is left of the first menu, which covers what is at its right.
    right_click_in_text(&mut w, 6);
    let first = strip(&w).expect("open");
    right_click_in_text(&mut w, 2);
    let second = strip(&w).unwrap_or_else(|| {
        let row = w.state().element("menu.TextFont").map(|row| row.rect);
        let (two, six) = (w.state().edited_text_caret_rect(2), w.state().edited_text_caret_rect(6));
        panic!(
            "a new strip: first {first:?}, menu row {row:?}, caret 2 {two:?}, caret 6 {six:?}, text {:?} {:?}",
            w.state().edited_text(),
            w.state().edited_text_selection()
        )
    });
    assert!(menu_open(&w), "with a new menu");
    assert_eq!(w.state().edited_text_selection(), Some((2, 2)), "a press off the selected words moves the caret, with a menu up too");
    assert!(second.left() < first.left(), "at the place of the second click: {first:?} {second:?}");
}

/// The strip is a toolbar named "Mini toolbar" whose two combo boxes give the face and the size, and Tab goes into it from the menu.
#[test]
fn the_text_strip_is_a_toolbar_and_the_keyboard_reaches_it() {
    let (mut w, _) = words_selected();
    right_click_in_text(&mut w, 5);
    let bar = w.get_by_role_and_label(Role::Toolbar, "Mini toolbar");
    let values: Vec<String> = bar.get_all(By::new().predicate(|node| node.value().is_some())).filter_map(|n| n.accesskit_node().value()).collect();
    assert!(values.iter().any(|v| v.parse::<f64>().is_ok()), "the size is read: {values:?}");
    assert!(values.iter().any(|v| !v.is_empty() && v.parse::<f64>().is_err()), "and the face: {values:?}");
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(focused_name(&w).as_deref(), Some("Font"), "Tab goes to the strip's first control");
    assert_eq!(w.state().edited_text(), Some("one two"), "and writes no tab into the text");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(focused_name(&w).as_deref(), Some("Font Size"));
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    w.rest();
    assert!(w.state().element("size.input").is_some(), "Down opens the size list");
}

/// Format Painter ends the strip.
#[test]
fn the_format_painter_ends_the_text_strip() {
    let (mut w, _) = words_selected();
    right_click_in_text(&mut w, 5);
    press(&mut w, "ribbon.mini.FormatPainter");
    w.rest();
    assert!(closed(&w));
}

/// The ribbon's commands keep their rules while the text is open, and one undo takes back a press of the strip.
#[test]
fn a_press_of_the_strip_is_one_undo_step() {
    let (mut w, a) = words_selected();
    right_click_in_text(&mut w, 5);
    let steps = undo_len(&w);
    press(&mut w, "ribbon.mini.Italic");
    w.rest();
    // What was typed is one step, and the style another.
    assert_eq!(undo_len(&w), steps + 2);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(styles(&w, a, 4, 7), (false, false));
}

/// The text strip's pictures: words selected and none, the menu and the strip, near each edge of the drawing, in the light and the dark theme. Set `MINI_TOOLBAR_DUMP` to the folder.
#[test]
#[ignore = "writes pictures for a person to look at"]
fn a_look_at_the_text_strip() {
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
        click_at(&mut w, 3.0, 5.0);
        key(&mut w, Key::F2, Modifiers::NONE);
        type_text(&mut w, "one two");
        for _ in 0..3 {
            key(&mut w, Key::ArrowLeft, Modifiers::SHIFT);
        }
        right_click_in_text(&mut w, 5);
        shot(&w, "1-words-selected");
        press(&mut w, "ribbon.mini.FontColorGallery.menu");
        w.rest();
        shot(&w, "2-font-colour-open");
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
        right_click_in_text(&mut w, 3);
        shot(&w, "3-a-caret");
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::Escape, Modifiers::NONE);
        // Near each edge: a box with words at each, its text open and a word selected.
        for (name, x, y) in [("right", 10.3, 5.0), ("left", 0.7, 5.0), ("top", 5.0, 7.4), ("bottom", 5.0, 1.1)] {
            crate::edit::text::editing::drag_tile_to(&mut w, "Rectangle", x, y);
            key(&mut w, Key::F2, Modifiers::NONE);
            type_text(&mut w, "edge");
            let spot = at(&w, x, y);
            right_click(&mut w, spot);
            shot(&w, &format!("4-near-the-{name}-edge"));
            for _ in 0..3 {
                key(&mut w, Key::Escape, Modifiers::NONE);
            }
        }
    }
}
