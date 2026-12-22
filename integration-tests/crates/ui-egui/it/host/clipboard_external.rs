//! A paste of what another program put on the system clipboard, through the window's own events and a clipboard of the tests' own in the place
//! of the system's. What is checked is the drawing, the selection, the history and what the window says.

use diacraft_engine::Session;
use diacraft_engine::doc::{Document, ForeignData, Owner, Resolver, ShapeType, TextPart};
use diacraft_engine::draw::shown_parts_with;
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::clipboard::clipboard_shapes::{Shared, blank, copy_all, drawing, key_event, paste, released, select, send, settle, shapes, window};
use crate::support::{Rest, Window, run_command};

const PNG: &str = "image/png";
const SVG: &str = "image/svg+xml";
const TEXT: &str = "text/plain;charset=utf-8";

/// A PNG of `width` by `height` pixels, one colour.
pub(crate) fn png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let pixels: Vec<u8> = [200u8, 30, 30, 255].iter().copied().cycle().take(width as usize * height as usize * 4).collect();
        writer.write_image_data(&pixels).unwrap();
    }
    out
}

/// The cached value of a cell of a shape of page 1.
fn cell(w: &Window, id: u32, name: &str) -> f64 {
    let doc = w.state().session().document().unwrap();
    let shape = doc.page(1).unwrap().shapes.iter().find(|s| s.id == id).unwrap();
    shape.sheet.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap()
}

/// The shapes of page 1 that are not among `before`.
fn added(w: &Window, before: &Document) -> Vec<u32> {
    let held: Vec<u32> = before.page(1).unwrap().shapes.iter().map(|s| s.id).collect();
    w.state().session().document().unwrap().page(1).unwrap().shapes.iter().map(|s| s.id).filter(|id| !held.contains(id)).collect()
}

fn document(w: &Window) -> Document {
    w.state().session().document().unwrap().clone()
}

/// A paste asked for at (`x`, `y`) inches, as the context menu's Paste asks it.
fn paste_at(w: &mut Window, x: f64, y: f64) {
    run_command(w, "clipboard.paste", json!({"x": x, "y": y}));
    settle(w);
}

#[test]
fn a_png_another_program_copied_supersedes_the_shapes_copied_before() {
    let desk = Shared::default();
    let mut a = window(drawing(false), 1, &desk, false);
    copy_all(&mut a);
    let picture = png(96, 48);
    desk.lock().unwrap().other_program_puts(&[(PNG, &picture)]);
    let before = document(&a);
    paste_at(&mut a, 3.0, 2.0);
    let made = added(&a, &before);
    assert_eq!(made.len(), 1, "one picture, not the shapes copied before: {:?}", a.state().notice());
    let id = made[0];
    let doc = document(&a);
    let shape = doc.page(1).unwrap().shapes.iter().find(|s| s.id == id).unwrap();
    assert_eq!(shape.kind, ShapeType::Foreign);
    let held = shape.foreign.as_ref().and_then(|f: &std::sync::Arc<ForeignData>| f.picture.as_ref()).unwrap();
    assert_eq!(held.bytes.as_ref(), picture.as_slice(), "the picture's bytes as they came");
    // 96 by 48 pixels at 96 pixels to the inch, centred where the paste was asked.
    for (name, want) in [("PinX", 3.0), ("PinY", 2.0), ("Width", 1.0), ("Height", 0.5)] {
        assert!((cell(&a, id, name) - want).abs() < 1e-9, "{name} {}", cell(&a, id, name));
    }
    assert_eq!(a.state().selection(), [id], "the picture pasted is selected");
    run_command(&mut a, "edit.undo", Value::Null);
    assert_eq!(document(&a), before, "one undo step");
}

#[test]
fn svg_and_labels_pasted_on_a_pending_clipboard_become_editable_shapes() {
    let desk = Shared::default();
    desk.lock().unwrap().hold_reads = true;
    let mut a = window(blank(), 1, &desk, false);
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="192" height="96" viewBox="0 0 192 96">
  <rect x="0" y="0" width="96" height="48" fill="#cc0000"/>
  <g transform="translate(96 48)"><rect x="0" y="0" width="96" height="48" fill="#0000cc"/></g>
</svg>"##;
    desk.lock().unwrap().other_program_puts(&[(SVG, svg), (TEXT, b"Alpha\nBeta")]);
    let before = document(&a);
    paste_at(&mut a, 4.0, 4.0);
    assert_eq!(document(&a), before, "nothing changes while the clipboard has not answered");
    desk.lock().unwrap().release_reads();
    settle(&mut a);
    let made = added(&a, &before);
    assert_eq!(made.len(), 2, "two editable shapes, not text and not a picture: {:?}", a.state().notice());
    let doc = document(&a);
    for id in &made {
        assert_ne!(doc.page(1).unwrap().shapes.iter().find(|s| s.id == *id).unwrap().kind, ShapeType::Foreign, "shapes, not a picture");
    }
    // The drawing's two rectangles of 1 in by 0.5 in, corner to corner, with the whole centred at (4, 4).
    let (first, second) = (made[0], made[1]);
    for (id, x, y) in [(first, 3.5, 4.25), (second, 4.5, 3.75)] {
        for (name, want) in [("PinX", x), ("PinY", y), ("Width", 1.0), ("Height", 0.5)] {
            assert!((cell(&a, id, name) - want).abs() < 1e-6, "{id} {name} {}", cell(&a, id, name));
        }
    }
    run_command(&mut a, "edit.undo", Value::Null);
    assert_eq!(document(&a), before, "one undo step");
}

#[test]
fn a_png_that_claims_a_hundred_thousand_pixels_a_side_is_refused_and_nothing_changes() {
    let desk = Shared::default();
    let mut a = window(drawing(false), 1, &desk, false);
    copy_all(&mut a);
    let mut lying = png(1, 1);
    lying[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    lying[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    desk.lock().unwrap().other_program_puts(&[(PNG, &lying), (TEXT, b"words")]);
    let before = document(&a);
    let selected = a.state().selection().to_vec();
    paste(&mut a);
    assert_eq!(document(&a), before);
    assert_eq!(a.state().selection(), selected);
    let notice = a.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("100000 by 100000 pixels") && notice.contains("megapixels"), "{notice}");
    run_command(&mut a, "edit.undo", Value::Null);
    assert_eq!(shapes(&a), 2, "the last undo step is still the drawing's own, the connector, not a refused paste");
}

#[test]
fn in_a_text_box_a_foreign_picture_changes_nothing_and_the_text_goes_to_the_box() {
    let desk = Shared::default();
    let mut w = window(drawing(false), 1, &desk, true);
    select(&mut w, &[1]);
    send(&mut w, key_event(Key::F2, Modifiers::NONE, false));
    w.rest();
    let picture = png(4, 4);
    desk.lock().unwrap().other_program_puts(&[(PNG, &picture), (TEXT, b"typed")]);
    send(&mut w, Event::Paste("typed".to_owned()));
    settle(&mut w);
    assert!(w.state().edited_text().is_some_and(|t| t.contains("typed")));
    assert_eq!(shapes(&w), 3);
    assert_eq!(desk.lock().unwrap().reads, 0, "a text box has its own clipboard");
}

/// The characters a shape of page 1 shows.
fn words(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    let res = Resolver::new(doc);
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    shown_parts_with(&res, &at).iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None }).collect()
}

#[test]
fn text_another_program_copied_becomes_a_text_box_where_pasted() {
    let desk = Shared::default();
    let mut a = window(drawing(false), 1, &desk, false);
    copy_all(&mut a);
    desk.lock().unwrap().other_program_puts(&[(TEXT, "Alpha\r\nÜnïcødé".as_bytes())]);
    let before = document(&a);
    paste_at(&mut a, 3.0, 2.0);
    let made = added(&a, &before);
    assert_eq!(made.len(), 1, "{:?}", a.state().notice());
    assert_eq!(words(&a, made[0]), "Alpha\nÜnïcødé");
    assert!((cell(&a, made[0], "PinX") - 3.0).abs() < 1e-9 && (cell(&a, made[0], "PinY") - 2.0).abs() < 1e-9);
    assert_eq!(a.state().selection(), made);
    run_command(&mut a, "edit.undo", Value::Null);
    assert_eq!(document(&a), before, "one undo step");
}

/// The window system's keys, egui's own paste event and the Paste of the ribbon and menus take the same way.
#[test]
fn the_keys_the_paste_event_and_the_ribbon_paste_the_same_content() {
    let picture = png(2, 2);
    for route in 0..3 {
        let desk = Shared::default();
        let mut w = window(blank(), 1, &desk, route == 1);
        desk.lock().unwrap().other_program_puts(&[(PNG, &picture)]);
        match route {
            0 => paste(&mut w),
            1 => {
                send(&mut w, key_event(Key::V, Modifiers::COMMAND, false));
                send(&mut w, released(Key::V, Modifiers::COMMAND));
                settle(&mut w);
            }
            _ => {
                run_command(&mut w, "clipboard.paste", Value::Null);
                settle(&mut w);
            }
        }
        assert_eq!(shapes(&w), 1, "route {route}: {:?}", w.state().notice());
        let doc = document(&w);
        assert_eq!(doc.page(1).unwrap().shapes.get(0).unwrap().kind, ShapeType::Foreign, "route {route}");
    }
}

#[test]
fn a_paste_waiting_for_the_clipboard_blocks_nothing_and_every_press_pastes_when_it_answers() {
    let desk = Shared::default();
    desk.lock().unwrap().hold_reads = true;
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[(PNG, &png(96, 96))]);
    paste(&mut w);
    paste(&mut w);
    assert_eq!(shapes(&w), 0, "nothing yet, and the frames went on");
    assert_eq!(desk.lock().unwrap().reads, 1, "one read for both presses");
    desk.lock().unwrap().release_reads();
    settle(&mut w);
    assert_eq!(shapes(&w), 2);
    let ids: Vec<u32> = document(&w).page(1).unwrap().shapes.iter().map(|s| s.id).collect();
    let step = crate::edit::clipboard::clipboard::page_step(&w);
    assert!((cell(&w, ids[1], "PinX") - cell(&w, ids[0], "PinX") - step).abs() < 1e-9, "the second a step on");
    assert_eq!(w.state().selection(), [ids[1]]);
    run_command(&mut w, "edit.undo", Value::Null);
    assert_eq!(shapes(&w), 1, "each paste is a step of its own");
}

#[test]
fn a_waiting_paste_is_dropped_by_another_drawing_or_a_newer_copy() {
    let desk = Shared::default();
    desk.lock().unwrap().hold_reads = true;
    let mut w = window(drawing(false), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[(PNG, &png(4, 4))]);
    paste(&mut w);
    run_command(&mut w, "file.new", Value::Null);
    desk.lock().unwrap().release_reads();
    settle(&mut w);
    assert_eq!(shapes(&w), 0, "nothing goes into another drawing");
    let mut w = window(drawing(false), 2, &desk, false);
    desk.lock().unwrap().other_program_puts(&[(PNG, &png(4, 4))]);
    paste(&mut w);
    copy_all(&mut w);
    desk.lock().unwrap().release_reads();
    settle(&mut w);
    assert_eq!(shapes(&w), 3, "a newer copy takes the place of the waiting paste");
}

#[test]
fn nothing_diacraft_can_paste_changes_nothing_and_says_so() {
    let desk = Shared::default();
    let mut w = window(drawing(false), 1, &desk, false);
    copy_all(&mut w);
    for offered in [&[("application/x-other", b"?".as_slice())][..], &[]] {
        desk.lock().unwrap().other_program_puts(offered);
        let before = document(&w);
        paste(&mut w);
        assert_eq!(document(&w), before);
        let notice = w.state().notice().unwrap_or_default().to_owned();
        assert!(notice.contains("nothing DiaCraft can paste"), "{notice}");
    }
}

#[test]
fn the_pictures_a_diacraft_copy_offers_paste_back_as_pictures_where_the_shapes_are_not_there() {
    for keep in [PNG, "text/html"] {
        let desk = Shared::default();
        let mut a = window(drawing(false), 1, &desk, false);
        copy_all(&mut a);
        let kept = desk.lock().unwrap().held.get(keep).cloned().unwrap();
        desk.lock().unwrap().other_program_puts(&[(keep, &kept), (TEXT, b"Alpha")]);
        let mut b = window(blank(), 2, &desk, false);
        paste(&mut b);
        assert_eq!(shapes(&b), 1, "{keep}: {:?}", b.state().notice());
        let doc = document(&b);
        let first = doc.page(1).unwrap().shapes.get(0).unwrap();
        let held = first.foreign.as_ref().and_then(|f| f.picture.as_ref()).unwrap().bytes.clone();
        assert!(held.starts_with(b"\x89PNG"), "{keep}");
    }
}

/// A file saved to a folder of the test's own.
pub(crate) fn saved_drawing(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("diacraft-ui-{name}-{}.diacraft", std::process::id()));
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "ellipse", "page": 1, "x": 3, "y": 3})).unwrap();
    s.execute("file.save_as", &json!({"path": path})).unwrap();
    path
}

#[test]
fn a_drawing_among_pasted_files_is_offered_and_opened_only_when_asked() {
    let path = saved_drawing("pasted");
    let uri = format!("file://{}\n", path.display()).into_bytes();
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[("text/uri-list", &uri)]);
    paste(&mut w);
    assert_eq!(shapes(&w), 0, "a paste opens nothing");
    assert!(w.state().is_modal_open(), "the drawing is offered: {:?}", w.state().notice());
    w.get_by_label("Cancel").click();
    settle(&mut w);
    assert!(!w.state().is_modal_open() && shapes(&w) == 0);
    paste(&mut w);
    w.get_by_label("Open").click();
    for _ in 0..200 {
        settle(&mut w);
        if shapes(&w) == 1 {
            break;
        }
    }
    assert_eq!(shapes(&w), 1, "the drawing is open: {:?}", w.state().notice());
    std::fs::remove_file(&path).unwrap();
}

/// N13: an SVG that cannot become shapes gives way to the picture beside it, which is pasted as a picture; with no other
/// format there, it is refused in words and nothing changes. Bytes that are no SVG leave the picture too.
#[test]
fn an_svg_that_cannot_become_shapes_gives_way_to_the_picture_beside_it() {
    let desk = Shared::default();
    let mut w = window(drawing(false), 1, &desk, false);
    let filtered =
        br##"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><filter id="f"/><rect width="9" height="9" filter="url(#f)"/></svg>"##;
    let picture = png(96, 48);
    desk.lock().unwrap().other_program_puts(&[(SVG, filtered), (PNG, &picture)]);
    let before = document(&w);
    paste_at(&mut w, 3.0, 2.0);
    let made = added(&w, &before);
    assert_eq!(made.len(), 1, "{:?}", w.state().notice());
    let doc = document(&w);
    let shape = doc.page(1).unwrap().shapes.iter().find(|s| s.id == made[0]).unwrap();
    assert_eq!(shape.kind, ShapeType::Foreign);
    let held = shape.foreign.as_ref().and_then(|f: &std::sync::Arc<ForeignData>| f.picture.as_ref()).unwrap();
    assert_eq!(held.bytes.as_ref(), picture.as_slice(), "the PNG beside the SVG, as it came");
    run_command(&mut w, "edit.undo", Value::Null);
    assert_eq!(document(&w), before, "one undo step");
    // Alone, it is refused with the reader's words.
    desk.lock().unwrap().other_program_puts(&[(SVG, filtered)]);
    paste(&mut w);
    assert_eq!(document(&w), before);
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("SVG") && notice.contains("filter"), "{notice}");
    desk.lock().unwrap().other_program_puts(&[(SVG, b"not a drawing"), (PNG, &png(4, 4))]);
    paste(&mut w);
    assert_eq!(added(&w, &before).len(), 1, "{:?}", w.state().notice());
}
