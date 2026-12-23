//! Paste Special, through the window's own keys,
//! ribbon and menus, against a clipboard of the tests' own in the place of the system's (`clipboard_shapes.rs`). No test reaches a real clipboard.

use std::time::{Duration, Instant};

use diacraft_clipboard::ClipboardError;
use diacraft_engine::doc::{Document, ShapeType};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{OneRead, PasteFormat, Platform, ShapesOffer, list_formats_on, read_format_on};
use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::dialogs::enter_key::focus_on;
use crate::edit::clipboard::clipboard_shapes::{Host, Shared, blank, drawing, key_event, released, send, settle, shapes, window};
use crate::edit::text::editing::{at, key};
use crate::host::clipboard_external::png;
use crate::host::clipboard_external_read::Clip;
use crate::support::{Rest, Window, call, click, controlled_with, fast_window, move_to, run_command};

const PNG: &str = "image/png";
const SVG: &str = "image/svg+xml";
const TEXT: &str = "text/plain;charset=utf-8";
const CTRL_ALT: Modifiers = Modifiers { alt: true, ctrl: false, shift: false, mac_cmd: false, command: true };

/// An SVG of one rectangle 1 in by 0.5 in.
const ONE_RECT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="48" viewBox="0 0 96 48"><rect x="0" y="0" width="96" height="48" fill="#cc0000"/></svg>"##;

/// Another program puts SVG, PNG and plain text there, the clipboard; the PNG's bytes.
fn svg_png_and_text(desk: &Shared) -> Vec<u8> {
    let picture = png(96, 48);
    desk.lock().unwrap().other_program_puts(&[(SVG, ONE_RECT), (PNG, &picture), (TEXT, b"Alpha")]);
    picture
}

fn special(w: &Window) -> Value {
    w.state().paste_special_state()
}

fn document(w: &Window) -> Document {
    w.state().session().document().unwrap().clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Ctrl+Alt+V pressed and let go, and the window comes to rest with what the clipboard answered.
fn ctrl_alt_v(w: &mut Window) {
    send(w, key_event(Key::V, CTRL_ALT, false));
    send(w, released(Key::V, CTRL_ALT));
    settle(w);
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

fn right_click_at(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// The one shape page 1 has.
fn only_shape(w: &Window) -> diacraft_engine::doc::Shape {
    let doc = document(w);
    let page = doc.page(1).unwrap();
    assert_eq!(page.shapes.len(), 1, "{:?}", w.state().notice());
    page.shapes.get(0).unwrap().as_ref().clone()
}

fn cell(shape: &diacraft_engine::doc::Shape, name: &str) -> f64 {
    shape.sheet.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap()
}

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}

/// Text as `CF_UNICODETEXT` holds it: UTF-16LE with its byte order mark and the NUL that ends it.
fn utf16le(text: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes.extend_from_slice(&[0, 0]);
    bytes
}

/// With SVG, PNG and plain text on the clipboard, Ctrl+V's partner Ctrl+Alt+V opens Paste Special: SVG, PNG and Unformatted Unicode Text in that
/// order, SVG selected, Paste link and Display as icon quiet, and nothing pasted. The same with the window system's raw keys.
#[test]
fn ctrl_alt_v_lists_svg_png_and_text_in_paste_order_with_svg_selected_and_link_and_icon_quiet() {
    for raw in [false, true] {
        let desk = Shared::default();
        let mut w = window(blank(), 1, &desk, raw);
        svg_png_and_text(&desk);
        ctrl_alt_v(&mut w);
        let state = special(&w);
        assert_eq!(state["phase"], json!("listed"), "raw keys {raw}: {state}");
        assert_eq!(state["formats"], json!(["svg", "png", "text"]));
        assert_eq!(state["names"], json!(["SVG", "PNG", "Unformatted Unicode Text"]));
        assert_eq!(state["selected"], json!("svg"), "the entry a plain Paste takes");
        assert_eq!(state["result"], json!("Pastes the drawing as shapes you can edit."));
        assert!(enabled(&w, "paste_special.paste") && enabled(&w, "paste_special.ok") && enabled(&w, "paste_special.cancel"));
        assert!(!enabled(&w, "paste_special.link"), "Paste link is shown and quiet");
        assert!(!enabled(&w, "paste_special.icon"), "Display as icon is shown and quiet");
        assert_eq!(shapes(&w), 0, "the key pastes nothing by itself");
        assert_eq!(desk.lock().unwrap().reads, 0, "and asks for no plain paste");
        assert!(desk.lock().unwrap().formats_read.is_empty(), "the list reads no format");
    }
}

/// Ctrl+V with the same clipboard still pastes as before, the first format (the SVG as a shape), and opens no dialog.
#[test]
fn ctrl_v_still_pastes_the_first_format_and_opens_no_dialog() {
    for raw in [false, true] {
        let desk = Shared::default();
        let mut w = window(blank(), 1, &desk, raw);
        svg_png_and_text(&desk);
        send(&mut w, key_event(Key::V, Modifiers::COMMAND, false));
        send(&mut w, released(Key::V, Modifiers::COMMAND));
        settle(&mut w);
        assert_eq!(special(&w), Value::Null, "raw keys {raw}: no dialog");
        assert_ne!(only_shape(&w).kind, ShapeType::Foreign, "raw keys {raw}: the SVG as a shape, not a picture");
        assert!(desk.lock().unwrap().formats_read.is_empty());
    }
}

/// PNG chosen and OK makes one picture of the PNG's bytes and no SVG shapes, selected, in one undo step; only the PNG was read.
#[test]
fn ok_with_png_selected_pastes_one_picture_and_no_svg_shapes_in_one_undo_step() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    let picture = svg_png_and_text(&desk);
    ctrl_alt_v(&mut w);
    hit(&mut w, "paste_special.as.png");
    assert_eq!(special(&w)["selected"], json!("png"));
    assert_eq!(special(&w)["result"], json!("Pastes a picture, which keeps its look and cannot be edited as shapes."));
    let (before, steps) = (document(&w), undo_steps(&w));
    hit(&mut w, "paste_special.ok");
    assert_eq!(special(&w), Value::Null, "the dialog closes: {:?}", w.state().notice());
    let shape = only_shape(&w);
    assert_eq!(shape.kind, ShapeType::Foreign, "a picture, not the SVG's shapes");
    assert_eq!(shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).unwrap().bytes.as_ref(), picture.as_slice());
    assert_eq!(w.state().selection(), [shape.id], "what was pasted is selected");
    assert_eq!(desk.lock().unwrap().formats_read, [PasteFormat::Png], "the PNG alone was read");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    run_command(&mut w, "edit.undo", Value::Null);
    assert_eq!(document(&w), before);
}

/// Cancel, or Escape, closes the dialog and changes nothing: no shape and no undo step.
#[test]
fn cancel_and_escape_change_nothing_and_make_no_undo_step() {
    for escape in [false, true] {
        let desk = Shared::default();
        let mut w = window(drawing(false), 1, &desk, false);
        svg_png_and_text(&desk);
        let (before, steps) = (document(&w), undo_steps(&w));
        ctrl_alt_v(&mut w);
        assert_eq!(special(&w)["phase"], json!("listed"));
        if escape {
            send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
            send(&mut w, released(Key::Escape, Modifiers::NONE));
            settle(&mut w);
        } else {
            hit(&mut w, "paste_special.cancel");
        }
        assert_eq!(special(&w), Value::Null, "escape {escape}");
        assert_eq!(document(&w), before, "escape {escape}");
        assert_eq!(undo_steps(&w), steps, "escape {escape}");
        assert!(desk.lock().unwrap().formats_read.is_empty());
    }
}

/// The clipboard changed between the list and OK: nothing is pasted, the dialog says so in words and lists what it holds now.
#[test]
fn a_clipboard_changed_before_ok_pastes_nothing_says_so_and_lists_again() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    svg_png_and_text(&desk);
    ctrl_alt_v(&mut w);
    hit(&mut w, "paste_special.as.png");
    desk.lock().unwrap().other_program_puts(&[(TEXT, b"Beta")]);
    let steps = undo_steps(&w);
    hit(&mut w, "paste_special.ok");
    assert_eq!(shapes(&w), 0, "nothing pasted");
    assert_eq!(undo_steps(&w), steps);
    let state = special(&w);
    assert_eq!(state["phase"], json!("listed"), "{state}");
    assert_eq!(state["formats"], json!(["text"]), "listed again");
    assert!(state["said"].as_str().is_some_and(|s| s.contains("changed") && s.contains("nothing was pasted")), "{state}");
    assert!(w.state().element("paste_special.said").is_some(), "said on the screen");
    // OK again takes the text there now.
    hit(&mut w, "paste_special.ok");
    assert_eq!(special(&w), Value::Null);
    assert_eq!(only_shape(&w).kind, ShapeType::Shape);
}

/// Plain text, and a web address held as text, each list one entry, Unformatted Unicode Text.
#[test]
fn plain_text_or_an_address_lists_one_entry_unformatted_unicode_text() {
    for text in ["Alpha", "https://example.org/a"] {
        let desk = Shared::default();
        let mut w = window(blank(), 1, &desk, false);
        desk.lock().unwrap().other_program_puts_text(text);
        ctrl_alt_v(&mut w);
        let state = special(&w);
        assert_eq!(state["names"], json!(["Unformatted Unicode Text"]), "{text}: {state}");
        assert_eq!(state["selected"], json!("text"));
        hit(&mut w, "paste_special.ok");
        assert_eq!(only_shape(&w).kind, ShapeType::Shape, "{text}: a text box");
    }
}

/// A bitmap lists one entry, Bitmap, whichever of Windows' two names carry it; and Windows' two names of text are one entry. The
/// list reads no format.
#[test]
fn a_bitmap_lists_one_entry_bitmap_whatever_names_carry_it() {
    let dib = [40u8, 0, 0, 0];
    for held in [&[("CF_DIB", &dib[..])][..], &[("CF_DIBV5", &dib[..]), ("CF_DIB", &dib[..])], &[("CF_DIB", &dib[..]), ("CF_DIBV5", &dib[..])]] {
        let mut clip = Clip::new(Platform::Windows, held);
        let listed = list_formats_on(&mut clip, Platform::Windows, deadline()).unwrap();
        assert_eq!(listed.formats, [PasteFormat::Bitmap], "{held:?}");
        assert_eq!(PasteFormat::Bitmap.name(), "Bitmap");
        assert!(clip.asked.is_empty(), "nothing read for the list");
    }
    let mut clip = Clip::new(Platform::Windows, &[("CF_UNICODETEXT", "A\0".as_bytes()), ("CF_TEXT", b"A\0"), ("CF_LOCALE", b"\x09\x04\0\0")]);
    assert_eq!(list_formats_on(&mut clip, Platform::Windows, deadline()).unwrap().formats, [PasteFormat::Text]);
}

/// The read of one format takes that format alone, by its reader: a broken PNG is refused in words and the text beside it is not read in its place; and a
/// clipboard whose change count moved since the list is changed, with nothing read.
#[test]
fn the_read_of_one_format_takes_no_other_and_sees_a_change_count_move() {
    let mut lying = png(1, 1);
    lying[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    lying[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    let words = utf16le("words");
    let mut clip = Clip::new(Platform::Windows, &[("PNG", &lying), ("CF_UNICODETEXT", &words)]);
    clip.counter = Some(7);
    let listed = list_formats_on(&mut clip, Platform::Windows, deadline()).unwrap();
    assert_eq!(listed.formats, [PasteFormat::Png, PasteFormat::Text]);
    let read = read_format_on(&mut clip, Platform::Windows, PasteFormat::Png, Some(&listed.snapshot), deadline());
    assert!(matches!(&read, OneRead::Read(ShapesOffer::Refused(why)) if why.contains("megapixels")), "{read:?}");
    assert_eq!(clip.asked.len(), 1, "the PNG alone: {:?}", clip.asked);
    clip.counter = Some(8);
    assert_eq!(read_format_on(&mut clip, Platform::Windows, PasteFormat::Text, Some(&listed.snapshot), deadline()), OneRead::Changed);
    assert_eq!(clip.asked.len(), 1, "nothing read once it changed");
    // A clipboard that is replaced while the format is read is changed too.
    let words = utf16le("words");
    let mut clip = Clip::new(Platform::Windows, &[("CF_UNICODETEXT", &words)]);
    clip.counter = Some(1);
    clip.replaced_by = Some(vec![("CF_UNICODETEXT".to_owned(), utf16le("other"))]);
    let listed = list_formats_on(&mut clip, Platform::Windows, deadline()).unwrap();
    assert_eq!(read_format_on(&mut clip, Platform::Windows, PasteFormat::Text, Some(&listed.snapshot), deadline()), OneRead::Changed);
}

/// The read failed, and the final listing of the formats did too: the read's words are kept, not Changed.
#[test]
fn a_failed_final_listing_keeps_the_read_error_that_timed_out() {
    let mut clip = Clip::new(Platform::Windows, &[("PNG", b"not a png")]);
    clip.refuse_reads = Some(ClipboardError::Timeout);
    clip.formats_fail_after = Some(1);
    let read = read_format_on(&mut clip, Platform::Windows, PasteFormat::Png, None, deadline());
    assert_eq!(read, OneRead::Read(ShapesOffer::Unreadable("the system clipboard did not answer in time".to_owned())));
}

/// An SVG that a plain Paste passes over for the picture beside it is the one format Paste Special reads when it is chosen: its
/// reader's words are said, and the PNG beside it is not read in its place.
#[test]
fn a_chosen_svg_with_no_editable_form_says_why_and_the_png_beside_it_is_not_read() {
    let picture: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><image href="x.png" width="5" height="5"/></svg>"#;
    let beside = png(9, 9);
    let mut clip = Clip::new(Platform::Unix, &[(SVG, picture), (PNG, &beside)]);
    let listed = list_formats_on(&mut clip, Platform::Unix, deadline()).unwrap();
    assert_eq!(listed.formats, [PasteFormat::Svg, PasteFormat::Png]);
    let read = read_format_on(&mut clip, Platform::Unix, PasteFormat::Svg, Some(&listed.snapshot), deadline());
    assert!(matches!(&read, OneRead::Read(ShapesOffer::Refused(why)) if why.contains("SVG")), "{read:?}");
    assert_eq!(clip.asked.len(), 1, "the SVG alone: {:?}", clip.asked);
}

/// A format refused by its reader is said in the dialog in words, nothing is pasted, and the text beside it does not take its place.
#[test]
fn a_refused_format_says_why_in_the_dialog_and_no_other_format_takes_its_place() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    let mut lying = png(1, 1);
    lying[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    lying[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    desk.lock().unwrap().other_program_puts(&[(PNG, &lying), (TEXT, b"words")]);
    ctrl_alt_v(&mut w);
    assert_eq!(special(&w)["formats"], json!(["png", "text"]));
    hit(&mut w, "paste_special.ok");
    assert_eq!(shapes(&w), 0);
    let state = special(&w);
    assert_eq!(state["phase"], json!("listed"), "the dialog stays: {state}");
    assert!(state["said"].as_str().is_some_and(|s| s.contains("megapixels")), "{state}");
    assert_eq!(desk.lock().unwrap().formats_read, [PasteFormat::Png]);
}

/// A clipboard with nothing DiaCraft reads lists nothing and says so, with OK quiet; one that cannot be read says why.
#[test]
fn an_empty_or_unreadable_clipboard_says_why_in_words_and_ok_is_quiet() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[("application/x-something-else", b"x")]);
    ctrl_alt_v(&mut w);
    assert_eq!(special(&w)["formats"], json!([]));
    assert!(w.state().element("paste_special.nothing").is_some(), "the dialog says it holds nothing DiaCraft can paste");
    assert!(!enabled(&w, "paste_special.ok"));
    hit(&mut w, "paste_special.cancel");
    desk.lock().unwrap().unavailable = true;
    ctrl_alt_v(&mut w);
    let state = special(&w);
    assert_eq!(state["phase"], json!("unlisted"), "{state}");
    assert!(state["said"].as_str().is_some_and(|s| s.contains("could not be read")), "{state}");
    assert!(!enabled(&w, "paste_special.ok"));
}

/// A call that names the format pastes it with no dialog, where it says; an unknown format is refused in words that list the ones it takes.
#[test]
fn a_call_that_names_the_format_pastes_it_with_no_dialog() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    svg_png_and_text(&desk);
    run_command(&mut w, "window.pasteSpecial", json!({"format": "text", "x": 3.0, "y": 2.0}));
    settle(&mut w);
    assert_eq!(special(&w), Value::Null, "no dialog");
    let shape = only_shape(&w);
    assert_eq!(shape.kind, ShapeType::Shape, "a text box, not the SVG");
    assert!((cell(&shape, "PinX") - 3.0).abs() < 1e-9 && (cell(&shape, "PinY") - 2.0).abs() < 1e-9);
    assert_eq!(desk.lock().unwrap().formats_read, [PasteFormat::Text]);
    let refused = w.state_mut().execute("window.pasteSpecial", &json!({"format": "webp"})).unwrap_err().to_string();
    assert!(refused.contains("webp") && refused.contains("gif") && refused.contains("excalidraw") && refused.contains("files"), "{refused}");
}

/// The item is quiet with no system clipboard to list (the browser, a test window), while a text box is open, and for a program's call over the control
/// channel, which never opens the dialog.
#[test]
fn the_item_is_quiet_without_a_clipboard_to_list_in_a_text_box_and_for_a_program() {
    let mut bare = fast_window(DiacraftApp::new(blank(), None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    bare.rest();
    assert!(bare.state().command_enabled("window.pasteSpecial").is_err());
    let desk = Shared::default();
    let mut w = window(drawing(false), 1, &desk, false);
    assert!(w.state().command_enabled("window.pasteSpecial").is_ok(), "a drawing and a clipboard that lists");
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    send(&mut w, key_event(Key::F2, Modifiers::NONE, false));
    w.rest();
    assert!(w.state().command_enabled("window.pasteSpecial").is_err(), "a text box is open");
    let (mut c, tx) = controlled_with(|app| app.with_system_clipboard(Box::new(Host(9, Shared::default()))));
    call(&mut c, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    let refused = call(&mut c, &tx, "engine.execute", json!({"command": "window.pasteSpecial", "params": {}})).unwrap_err();
    assert!(refused.contains("program"), "{refused}");
    assert_eq!(special(&c), Value::Null, "no dialog for a program");
}

/// Home › Clipboard › Paste › Paste Special... opens the dialog, from the Paste menu.
#[test]
fn the_paste_menu_item_opens_the_dialog() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts_text("Alpha");
    hit(&mut w, "ribbon.Home.PasteMenu.menu");
    assert!(enabled(&w, "menu.PasteSpecialDialog"));
    hit(&mut w, "menu.PasteSpecialDialog");
    assert_eq!(special(&w)["formats"], json!(["text"]));
}

/// The right-click menu of an empty part of the page and of a picture have Paste Special..., and a plain shape's has not. From the page's
/// menu the paste goes where the right click was.
#[test]
fn the_right_click_menus_of_the_page_and_of_a_picture_have_it_and_a_shapes_has_not() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts_text("Alpha");
    right_click_at(&mut w, 3.0, 2.0);
    assert!(enabled(&w, "menu.CanvasPasteSpecial"), "an empty part of the page");
    hit(&mut w, "menu.CanvasPasteSpecial");
    hit(&mut w, "paste_special.ok");
    let shape = only_shape(&w);
    // The click's point comes back from the screen's: a pixel is a hundredth of an inch or so.
    let (x, y) = (cell(&shape, "PinX"), cell(&shape, "PinY"));
    assert!((x - 3.0).abs() < 0.05 && (y - 2.0).abs() < 0.05, "where the right click was: {x}, {y}");
    let desk = Shared::default();
    let mut w = window(drawing(false), 1, &desk, false);
    right_click_at(&mut w, 2.0, 6.0);
    assert!(w.state().element("menu.CanvasPaste").is_some(), "the shape's menu is open");
    assert!(w.state().element("menu.CanvasPasteSpecial").is_none(), "a plain shape's menu has no Paste Special");
    send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
    w.rest();
    desk.lock().unwrap().other_program_puts(&[(PNG, &png(96, 48))]);
    run_command(&mut w, "window.pasteSpecial", json!({"format": "png", "x": 5.0, "y": 3.0}));
    settle(&mut w);
    right_click_at(&mut w, 5.0, 3.0);
    assert!(enabled(&w, "menu.CanvasPasteSpecial"), "a picture's menu has it");
}

/// Pictures of the dialog as DiaCraft draws it, written to the folder `PASTE_SPECIAL_DUMP` names, for a person to look at: in a narrow and a wide window, at
/// 100% and 125%, in each theme, with the list, PNG chosen, a refusal, a changed clipboard and an empty one. Not a test of anything.
#[test]
#[ignore = "writes pictures of the dialog to PASTE_SPECIAL_DUMP, for a person to look at"]
fn a_look_at_the_dialog() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PASTE_SPECIAL_DUMP").expect("PASTE_SPECIAL_DUMP names the folder to write to"));
    for (size, width) in [([640.0_f32, 480.0_f32], "narrow"), ([1280.0, 860.0], "wide")] {
        for (ppp, scale) in [(1.0_f32, "100"), (1.25, "125")] {
            for theme in ["light", "dark"] {
                let textures = Textures::default();
                let desk = Shared::default();
                let app = DiacraftApp::new(drawing(false), None)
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
                svg_png_and_text(&desk);
                ctrl_alt_v(&mut w);
                shot(&w, "1-listed");
                hit(&mut w, "paste_special.as.png");
                shot(&w, "2-png");
                desk.lock().unwrap().other_program_puts(&[(TEXT, b"Beta")]);
                hit(&mut w, "paste_special.ok");
                shot(&w, "3-changed");
                hit(&mut w, "paste_special.cancel");
                let mut lying = png(1, 1);
                lying[16..20].copy_from_slice(&100_000u32.to_be_bytes());
                lying[20..24].copy_from_slice(&100_000u32.to_be_bytes());
                desk.lock().unwrap().other_program_puts(&[(PNG, &lying), (TEXT, b"words")]);
                ctrl_alt_v(&mut w);
                hit(&mut w, "paste_special.ok");
                shot(&w, "4-refused");
                hit(&mut w, "paste_special.cancel");
                desk.lock().unwrap().other_program_puts(&[("application/x-something-else", b"x")]);
                ctrl_alt_v(&mut w);
                shot(&w, "5-empty");
                hit(&mut w, "paste_special.cancel");
                right_click_at(&mut w, 4.0, 3.0);
                shot(&w, "6-page-menu");
            }
        }
    }
}

/// The OK pastes where a plain Paste would: after a click on empty paper with nothing selected, at the click.
#[test]
fn ok_after_a_click_on_empty_paper_pastes_at_the_click() {
    let desk = Shared::default();
    let mut w = window(drawing(false), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[(TEXT, b"Alpha")]);
    crate::edit::text::editing::click_at(&mut w, 3.0, 2.0);
    ctrl_alt_v(&mut w);
    hit(&mut w, "paste_special.ok");
    assert_eq!(special(&w), Value::Null, "the dialog closes: {:?}", w.state().notice());
    let doc = document(&w);
    let shape = doc.page(1).unwrap().shapes.iter().next_back().unwrap();
    let (x, y) = (cell(shape, "PinX"), cell(shape, "PinY"));
    assert!((x - 3.0).abs() < 0.02 && (y - 2.0).abs() < 0.02, "at the click: ({x}, {y})");
}

/// Enter on a row of the As list presses the row, and not OK as well.
#[test]
fn enter_on_a_row_of_the_list_selects_it_and_pastes_nothing() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    svg_png_and_text(&desk);
    ctrl_alt_v(&mut w);
    focus_on(&mut w, "paste_special.as.png", "PNG");
    key(&mut w, Key::Enter, Modifiers::NONE);
    let state = special(&w);
    assert_eq!((&state["phase"], &state["selected"]), (&json!("listed"), &json!("png")), "Enter pasted too");
    assert_eq!(shapes(&w), 0);
}
