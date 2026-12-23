//! Paste as Hyperlink, through
//! the window's ribbon, against a clipboard of the tests' own in the place of the system's (`clipboard_shapes.rs`). No test reaches a real clipboard.
//! Drawings are made with US units, so that a page and its inches are the same on every system.

use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_engine::Session;
use diacraft_engine::doc::{Document, Owner, Resolver, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::native_fragment;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::clipboard::clipboard_shapes::{Host, Shared, key_event, released, select, send, settle, shapes, window};
use crate::support::{Rest, Window, call, click, controlled_with, fast_window, run_command};

const TEXT: &str = "text/plain;charset=utf-8";
const SHAPES: &str = "application/x-diacraft-shapes";

/// A folder of its own under the temporary folder, removed when it goes.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-ui-hyperlink-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A drawing in US units, empty, or with two rectangles (1 and 2) and with `saved_as` saved there first.
fn session(rectangles: bool, saved_as: Option<&str>) -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    if rectangles {
        for x in [2.0, 6.0] {
            s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0})).unwrap();
        }
        s.execute("shape.set_text", &json!({"id": 1, "text": "Alpha"})).unwrap();
    }
    if let Some(path) = saved_as {
        s.execute("file.save_as", &json!({"path": path})).unwrap();
    }
    s
}

fn document(w: &Window) -> Document {
    w.state().session().document().unwrap().clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// A click on what is called `name`, and the window comes to rest with what the clipboard answered.
fn hit(w: &mut Window, name: &str) {
    let centre = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, centre);
    settle(w);
}

/// Opens Home › Clipboard › Paste's menu, and the window comes to rest with the clipboard's list.
fn open_paste_menu(w: &mut Window) {
    hit(w, "ribbon.Home.PasteMenu.menu");
    assert!(w.state().element("menu.PasteAsHyperlink").is_some(), "the Paste menu shows Paste as Hyperlink");
}

/// Home › Clipboard › Paste › Paste as Hyperlink, which must be enabled.
fn paste_as_hyperlink(w: &mut Window) {
    open_paste_menu(w);
    assert!(enabled(w, "menu.PasteAsHyperlink"), "the item is enabled: {:?}", w.state().command_enabled("window.pasteAsHyperlink"));
    hit(w, "menu.PasteAsHyperlink");
}

fn says(w: &Window, words: &str) -> bool {
    w.state().notice().is_some_and(|n| n.contains(words))
}

fn words(d: &Document, id: u32) -> String {
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    shown_parts_with(&res, &at).iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None }).collect()
}

fn links(w: &mut Window, id: u32) -> Vec<Value> {
    w.state_mut().execute("hyperlink.list", &json!({"id": id})).unwrap()["links"].as_array().unwrap().clone()
}

/// The ids of the page's shapes, in order.
fn top(w: &Window) -> Vec<u32> {
    document(w).page(1).unwrap().shapes.iter().map(|s| s.id).collect()
}

/// With `  https://example.org/a  ` on the clipboard and a rectangle selected, Home › Clipboard › Paste › Paste as Hyperlink makes one new text shape
/// showing the address trimmed, with one Hyperlink row whose address and description are that, in one undo step; the new shape is selected, and the
/// rectangle is unchanged.
#[test]
fn an_address_on_the_clipboard_makes_one_text_shape_with_one_link() {
    let desk = Shared::default();
    let mut w = window(session(true, None), 1, &desk, false);
    select(&mut w, &[1]);
    let rectangle = document(&w).page(1).unwrap().shapes.get(0).unwrap().clone();
    let steps = undo_steps(&w);
    desk.lock().unwrap().other_program_puts_text("  https://example.org/a  ");
    paste_as_hyperlink(&mut w);
    let ids = top(&w);
    assert_eq!(ids.len(), 3, "one new shape: {:?}", w.state().notice());
    let made = ids[2];
    assert_eq!(words(&document(&w), made), "https://example.org/a", "the spaces at its ends are trimmed");
    let listed = links(&mut w, made);
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert_eq!((&listed[0]["address"], &listed[0]["description"]), (&json!("https://example.org/a"), &json!("https://example.org/a")));
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(w.state().selection(), [made], "the new shape is selected");
    assert_eq!(document(&w).page(1).unwrap().shapes.get(0).unwrap(), &rectangle, "the rectangle selected first is unchanged");
    assert!(links(&mut w, 1).is_empty(), "no link was added to the rectangle");
    assert_eq!(desk.lock().unwrap().formats_read, [diacraft_ui_egui::system_clipboard::PasteFormat::Text], "only the text was read");
}

/// Text that is not one address (`two words`) makes nothing, and says why in words (the item cannot know the text before it is read).
#[test]
fn text_that_is_not_one_address_makes_nothing_and_says_why() {
    let desk = Shared::default();
    let mut w = window(session(true, None), 1, &desk, false);
    let (before, steps) = (document(&w), undo_steps(&w));
    desk.lock().unwrap().other_program_puts_text("two words");
    paste_as_hyperlink(&mut w);
    assert!(says(&w, "is not one web, FTP, mail or file address"), "{:?}", w.state().notice());
    assert_eq!(document(&w), before, "nothing is pasted");
    assert_eq!(undo_steps(&w), steps);
}

/// An empty clipboard, or one holding nothing that can give a link (a picture alone), leaves the item quiet while the Paste menu shows it.
#[test]
fn an_empty_clipboard_leaves_the_item_quiet() {
    let desk = Shared::default();
    let mut w = window(session(true, None), 1, &desk, false);
    open_paste_menu(&mut w);
    assert!(!enabled(&w, "menu.PasteAsHyperlink"), "nothing on the clipboard");
    let refused = w.state().command_enabled("window.pasteAsHyperlink").unwrap_err();
    assert!(refused.contains("no address and no DiaCraft shapes"), "{refused}");
    assert!(enabled(&w, "menu.PasteSpecialDialog"), "Paste Special is as it was");
    send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
    settle(&mut w);
    desk.lock().unwrap().other_program_puts(&[("image/png", &crate::host::clipboard_external::png(8, 8))]);
    open_paste_menu(&mut w);
    assert!(!enabled(&w, "menu.PasteAsHyperlink"), "a picture alone gives no link");
    assert!(desk.lock().unwrap().formats_read.is_empty(), "the menu reads no format, it lists them");
    send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
    settle(&mut w);
    assert!(w.state().command_enabled("window.pasteAsHyperlink").is_ok(), "with the menu closed the clipboard is not listed");
}

/// The window `id` that copies rectangles 1 and 2 of a drawing saved as `saved_as` (or never saved) onto `desk`.
fn copy_from(desk: &Shared, id: u32, saved_as: Option<&str>) -> Window {
    let mut w = window(session(true, saved_as), id, desk, false);
    select(&mut w, &[1, 2]);
    send(&mut w, Event::Copy);
    settle(&mut w);
    assert!(desk.lock().unwrap().held.contains_key(SHAPES), "the copy is on the clipboard as shapes");
    w
}

/// Two rectangles copied from a drawing saved as `plan.diacraft` hold its path in DiaCraft's own format and nowhere else (not the
/// text, HTML, SVG, PNG or the web page's copy and its map); Paste as Hyperlink in another window makes one text shape `plan.diacraft` with one Hyperlink
/// row whose address is the path, and pastes no rectangle.
#[test]
fn a_copy_from_a_saved_drawing_pastes_a_link_to_its_file() {
    let dir = Dir::new();
    let path = dir.path("plan.diacraft");
    let desk = Shared::default();
    copy_from(&desk, 1, Some(&path));
    {
        let held = &desk.lock().unwrap().held;
        assert_eq!(native_fragment::source_of(&held[SHAPES]).unwrap().as_deref(), Some(path.as_str()), "DiaCraft's own format names the file");
        let folder = dir.0.to_str().unwrap();
        for (name, bytes) in held.iter().filter(|(name, _)| name.as_str() != SHAPES) {
            for part in [path.as_str(), folder, "plan.diacraft"] {
                assert!(!bytes.windows(part.len()).any(|w| w == part.as_bytes()), "{name} holds {part}");
            }
        }
        for name in [
            SHAPES,
            "application/web;type=\"custom/formatmap\"",
            "application/web;type=\"custom/format0\"",
            "image/svg+xml",
            "image/png",
            "text/html",
        ] {
            assert!(held.contains_key(name), "the copy holds {name} too: {:?}", held.keys().collect::<Vec<_>>());
        }
        assert!(!held.contains_key(TEXT), "a copy that holds shapes offers no plain text");
    }
    let mut other = window(session(false, None), 2, &desk, false);
    let steps = undo_steps(&other);
    paste_as_hyperlink(&mut other);
    let ids = top(&other);
    assert_eq!(ids.len(), 1, "one text shape, and no rectangle pasted: {:?}", other.state().notice());
    assert_eq!(words(&document(&other), ids[0]), "plan.diacraft", "the file's name without its folder (provisional)");
    let listed = links(&mut other, ids[0]);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["address"], json!(path));
    assert_eq!(listed[0]["description"], json!("plan.diacraft"));
    assert_eq!(listed[0]["sub_address"], json!(""), "no sub-address (provisional)");
    assert_eq!(undo_steps(&other), steps + 1);
    assert_eq!(other.state().selection(), [ids[0]]);
}

/// The same rectangles copied from a drawing never saved name no file; Paste as Hyperlink pastes nothing and says why (provisional (b)).
#[test]
fn a_copy_from_a_drawing_never_saved_gives_no_link() {
    let desk = Shared::default();
    copy_from(&desk, 1, None);
    assert_eq!(native_fragment::source_of(&desk.lock().unwrap().held[SHAPES]).unwrap(), None);
    let mut other = window(session(false, None), 2, &desk, false);
    let steps = undo_steps(&other);
    paste_as_hyperlink(&mut other);
    assert!(says(&other, "name no drawing file to link to"), "{:?}", other.state().notice());
    assert_eq!(shapes(&other), 0, "nothing is pasted");
    assert_eq!(undo_steps(&other), steps);
}

/// What a browser's copy is: the shapes only in the web page's custom format and its map. Even from a saved drawing it names no file, so Paste as Hyperlink
/// pastes nothing and says why; a plain Paste still pastes the shapes.
#[test]
fn a_copy_a_web_page_holds_gives_no_link() {
    let dir = Dir::new();
    let desk = Shared::default();
    copy_from(&desk, 1, Some(&dir.path("plan.diacraft")));
    {
        let mut held = desk.lock().unwrap();
        held.held.retain(|name, _| name != SHAPES && name != TEXT && !name.starts_with("image/") && name != "text/html");
        held.owner = None;
        assert!(!held.held.is_empty(), "the web page's copy and its map");
    }
    let mut other = window(session(false, None), 2, &desk, false);
    paste_as_hyperlink(&mut other);
    assert!(says(&other, "name no drawing file to link to"), "{:?}", other.state().notice());
    assert_eq!(shapes(&other), 0);
    send(&mut other, key_event(Key::V, Modifiers::COMMAND, false));
    send(&mut other, released(Key::V, Modifiers::COMMAND));
    settle(&mut other);
    assert_eq!(shapes(&other), 2, "a plain Paste takes the web page's copy as shapes");
}

/// Ctrl+V and Paste Special are as they were with a copy that names its file: Ctrl+V pastes the two rectangles, Paste Special lists DiaCraft Shapes first.
#[test]
fn ctrl_v_and_paste_special_are_unchanged() {
    let dir = Dir::new();
    let desk = Shared::default();
    copy_from(&desk, 1, Some(&dir.path("plan.diacraft")));
    let mut other = window(session(false, None), 2, &desk, false);
    send(&mut other, key_event(Key::V, Modifiers::COMMAND, false));
    send(&mut other, released(Key::V, Modifiers::COMMAND));
    settle(&mut other);
    assert_eq!(shapes(&other), 2, "Ctrl+V pastes the rectangles, not a link");
    assert!(desk.lock().unwrap().formats_read.is_empty(), "Ctrl+V reads no format alone");
    let ctrl_alt = Modifiers { alt: true, ctrl: false, shift: false, mac_cmd: false, command: true };
    send(&mut other, key_event(Key::V, ctrl_alt, false));
    send(&mut other, released(Key::V, ctrl_alt));
    settle(&mut other);
    let special = other.state().paste_special_state();
    assert_eq!(special["formats"][0], json!("shapes"), "{special}");
    assert_eq!(shapes(&other), 2, "Ctrl+Alt+V opens the dialog and pastes nothing");
}

/// The item is quiet with no system clipboard to list (the browser, a window with no host), while a text box is open, and for a program's call over the
/// control channel; a call that gives a place puts the shape there, and no call opens a dialog.
#[test]
fn the_item_is_quiet_where_it_cannot_read_and_a_call_goes_where_it_says() {
    let mut bare = fast_window(DiacraftApp::new(session(true, None), None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    bare.rest();
    let refused = bare.state().command_enabled("window.pasteAsHyperlink").unwrap_err();
    assert!(refused.contains("no system clipboard here"), "{refused}");
    let desk = Shared::default();
    let mut w = window(session(true, None), 1, &desk, false);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, key_event(Key::F2, Modifiers::NONE, false));
    w.rest();
    assert!(w.state().command_enabled("window.pasteAsHyperlink").is_err(), "a text box is open");
    send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
    w.rest();
    desk.lock().unwrap().other_program_puts_text("mailto:someone@example.org");
    run_command(&mut w, "window.pasteAsHyperlink", json!({"x": 3.0, "y": 2.0}));
    settle(&mut w);
    let made = *top(&w).last().unwrap();
    let shape = document(&w).page(1).unwrap().shapes.iter().find(|s| s.id == made).unwrap().clone();
    let cell = |name: &str| shape.sheet.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((cell("PinX") - 3.0).abs() < 1e-9 && (cell("PinY") - 2.0).abs() < 1e-9, "where the call said");
    assert_eq!(words(&document(&w), made), "mailto:someone@example.org");
    let refused = w.state_mut().execute("window.pasteAsHyperlink", &json!({"x": 3.0})).unwrap_err().to_string();
    assert!(refused.contains("go together"), "{refused}");
    let (mut c, tx) = controlled_with(|app| app.with_system_clipboard(Box::new(Host(9, Shared::default()))));
    call(&mut c, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    let refused = call(&mut c, &tx, "engine.execute", json!({"command": "window.pasteAsHyperlink", "params": {}})).unwrap_err();
    assert!(refused.contains("program"), "{refused}");
}

/// Pictures of Paste as Hyperlink as DiaCraft draws it, written to the folder `PASTE_HYPERLINK_DUMP` names, for a person to look at: in a narrow and a wide
/// window, at 100% and 125%, in each theme, with the Paste menu open on an empty clipboard and on an address, the link made, and a refusal. Not a test of
/// anything.
#[test]
#[ignore = "writes pictures of Paste as Hyperlink to PASTE_HYPERLINK_DUMP, for a person to look at"]
fn a_look_at_paste_as_hyperlink() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PASTE_HYPERLINK_DUMP").expect("PASTE_HYPERLINK_DUMP names the folder to write to"));
    for (size, width) in [([640.0_f32, 480.0_f32], "narrow"), ([1280.0, 860.0], "wide")] {
        for (ppp, scale) in [(1.0_f32, "100"), (1.25, "125")] {
            for theme in ["light", "dark"] {
                let textures = Textures::default();
                let desk = Shared::default();
                let app = DiacraftApp::new(session(true, None), None)
                    .with_inline_pictures(bundled_drawer())
                    .with_system_clipboard(Box::new(Host(1, desk.clone())));
                let mut w = egui_kittest::Harness::builder()
                    .with_size(size)
                    .with_pixels_per_point(ppp)
                    .with_step_dt(1.0 / 60.0)
                    .renderer(textures.clone())
                    .build_eframe(|_| {
                        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
                    });
                w.rest();
                run_command(&mut w, "window.theme", json!({ "theme": theme }));
                let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{width}-{scale}-{theme}-{name}.png")), paint(w, &textures));
                open_paste_menu(&mut w);
                shot(&w, "1-menu-empty-clipboard");
                send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
                settle(&mut w);
                desk.lock().unwrap().other_program_puts_text("  https://example.org/a  ");
                open_paste_menu(&mut w);
                shot(&w, "2-menu-address");
                hit(&mut w, "menu.PasteAsHyperlink");
                shot(&w, "3-link-made");
                desk.lock().unwrap().other_program_puts_text("two words");
                paste_as_hyperlink(&mut w);
                shot(&w, "4-refused");
            }
        }
    }
}
