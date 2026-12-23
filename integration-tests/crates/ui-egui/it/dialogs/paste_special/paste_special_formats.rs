//! Every format Paste Special lists, pasted from real bytes: each is put on a clipboard of the
//! tests' own alone, the dialog lists it, OK pastes it as its Result line says, and one Undo takes it away. No test reaches a real clipboard.

use std::time::{Duration, Instant};

use diacraft_engine::doc::{Document, Owner, Resolver, Shape, ShapeType, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::{ClipboardOffer, Received, Session};
use diacraft_ui_egui::system_clipboard::{OneRead, PasteFormat, Platform, ShapesOffer, list_formats_on, list_paste_formats_on, read_format_on};
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::clipboard::clipboard_shapes::{Shared, blank, copy_all, drawing, key_event, released, send, settle, window};
use crate::host::clipboard_external::png;
use crate::host::clipboard_external_read::Clip;
use crate::support::{Window, click, run_command};

const CTRL_ALT: Modifiers = Modifiers { alt: true, ctrl: false, shift: false, mac_cmd: false, command: true };
/// A GIF 2 pixels by 1: its header, a colour table, one frame and the trailer.
const GIF: &[u8] = b"GIF89a\x02\0\x01\0\x80\0\0\0\0\0\xff\xff\xff,\0\0\0\0\x02\0\x01\0\0\x02\x02\x44\x0a\0;";

const TEXT: &str = "text/plain;charset=utf-8";

const TWO_RECTS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="192" height="96" viewBox="0 0 192 96"><rect x="0" y="0" width="96" height="48" fill="#cc0000"/><rect x="96" y="48" width="96" height="48" fill="#0000cc"/></svg>"##;

/// What one format makes of its bytes.
enum Makes {
    /// Shapes to edit, this many, none of them a picture.
    Shapes(usize),
    /// One picture of these bytes as they came.
    Picture(Vec<u8>),
    /// One picture, made from the pixels: a PNG.
    PngOfPixels,
    /// One text box with these words.
    Words(&'static str),
}

fn document(w: &Window) -> Document {
    w.state().session().document().unwrap().clone()
}

fn page_shapes(doc: &Document) -> Vec<Shape> {
    doc.page(1).unwrap().shapes.iter().map(|s| s.as_ref().clone()).collect()
}

fn words_of(doc: &Document, shape: &Shape) -> String {
    let at = doc.find_shape(Owner::Page(1), shape.id).unwrap();
    let parts = shown_parts_with(&Resolver::new(doc), &at).into_owned();
    parts.iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None }).collect::<String>().trim_end().to_owned()
}

fn check(name: &str, doc: &Document, makes: &Makes) {
    let made = page_shapes(doc);
    let picture = || {
        assert_eq!(made.len(), 1, "{name}: one picture");
        assert_eq!(made[0].kind, ShapeType::Foreign, "{name}: a picture");
        made[0].foreign.as_ref().and_then(|f| f.picture.as_ref()).unwrap_or_else(|| panic!("{name}: the picture has bytes")).bytes.to_vec()
    };
    match makes {
        Makes::Shapes(count) => {
            assert_eq!(made.len(), *count, "{name}: shapes");
            assert!(made.iter().all(|s| s.kind != ShapeType::Foreign), "{name}: shapes to edit, not a picture");
        }
        Makes::Picture(bytes) => assert_eq!(&picture(), bytes, "{name}: its bytes as they came"),
        Makes::PngOfPixels => assert!(picture().starts_with(b"\x89PNG"), "{name}: a PNG of its pixels"),
        Makes::Words(words) => {
            assert_eq!(made.len(), 1, "{name}: one text box");
            assert_eq!(made[0].kind, ShapeType::Shape, "{name}: a text box");
            assert_eq!(words_of(doc, &made[0]), *words, "{name}: its words");
        }
    }
}

/// A packed bitmap of one 24-bit pixel.
fn dib() -> Vec<u8> {
    let mut out = 40u32.to_le_bytes().to_vec();
    for v in [1i32, 1] {
        out.extend(v.to_le_bytes());
    }
    out.extend([1, 0, 24, 0]);
    out.extend([0; 24]);
    out.extend([3, 2, 1, 0]);
    out
}

fn bmp() -> Vec<u8> {
    let body = dib();
    let mut out = b"BM".to_vec();
    out.extend((14 + body.len() as u32).to_le_bytes());
    out.extend([0; 4]);
    out.extend(54u32.to_le_bytes());
    out.extend(body);
    out
}

/// An EMF of its header record, whose frame is 20 by 10 mm, and the end record.
fn emf() -> Vec<u8> {
    let mut out = Vec::new();
    for v in [1u32, 108] {
        out.extend(v.to_le_bytes());
    }
    for v in [0i32, 0, 79, 39, 0, 0, 2000, 1000] {
        out.extend(v.to_le_bytes());
    }
    for v in [0x464D_4520u32, 0x10000, 128, 2] {
        out.extend(v.to_le_bytes());
    }
    out.extend([4, 0, 0, 0]);
    for v in [0u32, 0, 0, 320, 160, 80, 40, 0, 0, 0, 80_000, 40_000, 14, 20, 0, 16, 20] {
        out.extend(v.to_le_bytes());
    }
    out
}

/// A placeable WMF of one inch by half an inch, holding the end record alone.
fn wmf() -> Vec<u8> {
    let mut out = vec![0xD7, 0xCD, 0xC6, 0x9A, 0, 0, 0, 0, 0, 0];
    for v in [1440u16, 720, 1440, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    let checksum = out.as_chunks::<2>().0.iter().fold(0u16, |sum, w| sum ^ u16::from_le_bytes(*w));
    for v in [checksum, 1, 9, 0x0300, 12, 0, 0, 3, 0, 0, 3, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    out
}

fn tiff() -> Vec<u8> {
    use tiff::encoder::{TiffEncoder, colortype};
    let mut out = std::io::Cursor::new(Vec::new());
    TiffEncoder::new(&mut out).unwrap().write_image::<colortype::RGB8>(2, 1, &[1, 2, 3, 4, 5, 6]).unwrap();
    out.into_inner()
}

/// Opens Paste Special with its key, takes the only entry it lists and presses OK.
fn paste_the_one_entry(w: &mut Window, name: &str, format: PasteFormat) {
    send(w, key_event(Key::V, CTRL_ALT, false));
    send(w, released(Key::V, CTRL_ALT));
    settle(w);
    let state = w.state().paste_special_state();
    assert_eq!(state["formats"], json!([format.id()]), "{name}: the one entry, {state}");
    assert_eq!(state["result"], json!(format.result()), "{name}");
    let ok = w.state().element("paste_special.ok").unwrap_or_else(|| panic!("{name}: OK is not drawn")).rect.center();
    click(w, ok);
    settle(w);
    assert_eq!(w.state().paste_special_state(), Value::Null, "{name}: the dialog closes, {:?}", w.state().notice());
}

/// Each format under the name this system's programs give it, through the dialog: what its Result line says, in one undo step.
#[test]
fn every_format_of_the_list_pastes_what_its_result_line_says_in_one_undo_step() {
    let picture = png(96, 48);
    let file = std::env::temp_dir().join(format!("diacraft-ui-paste-special-{}.png", std::process::id()));
    std::fs::write(&file, &picture).unwrap();
    let files = format!("file://{}\r\n", file.display()).into_bytes();
    let jpeg = diacraft_testkit::scenejson_media::jpeg();
    let cases: Vec<(&str, PasteFormat, &str, Vec<u8>, Makes)> = vec![
        ("SVG", PasteFormat::Svg, "image/svg+xml", TWO_RECTS.to_vec(), Makes::Shapes(2)),
        ("EMF", PasteFormat::Emf, "image/x-emf", emf(), Makes::Picture(emf())),
        ("WMF", PasteFormat::Wmf, "image/x-wmf", wmf(), Makes::Picture(wmf())),
        ("PNG", PasteFormat::Png, "image/png", picture.clone(), Makes::Picture(picture.clone())),
        ("BMP", PasteFormat::Bmp, "image/bmp", bmp(), Makes::Picture(bmp())),
        ("TIFF", PasteFormat::Tiff, "image/tiff", tiff(), Makes::PngOfPixels),
        ("JPEG", PasteFormat::Jpeg, "image/jpeg", jpeg.clone(), Makes::Picture(jpeg)),
        ("GIF", PasteFormat::Gif, "image/gif", GIF.to_vec(), Makes::Picture(GIF.to_vec())),
        ("HTML words", PasteFormat::Html, "text/html", b"<p>Alpha <b>beta</b></p>".to_vec(), Makes::Words("Alpha beta")),
        ("rich text", PasteFormat::Rtf, "text/rtf", br"{\rtf1\ansi Alpha \b beta\b0}".to_vec(), Makes::Words("Alpha beta")),
        ("text", PasteFormat::Text, "text/plain;charset=utf-8", b"Alpha beta".to_vec(), Makes::Words("Alpha beta")),
        ("a list of files", PasteFormat::Files, "text/uri-list", files, Makes::Picture(picture)),
    ];
    for (name, format, mime, bytes, makes) in &cases {
        let desk = Shared::default();
        let mut w = window(blank(), 1, &desk, false);
        desk.lock().unwrap().other_program_puts(&[(mime, bytes)]);
        let before = document(&w);
        paste_the_one_entry(&mut w, name, *format);
        check(name, &document(&w), makes);
        run_command(&mut w, "edit.undo", Value::Null);
        assert_eq!(document(&w), before, "{name}: one undo step");
    }
    std::fs::remove_file(&file).unwrap();
}

/// The shapes another window copied, chosen by their name: the same shapes with their words, to edit.
#[test]
fn the_shapes_of_another_window_are_the_first_entry_and_paste_as_shapes() {
    let desk = Shared::default();
    let mut from = window(drawing(false), 1, &desk, false);
    copy_all(&mut from);
    let copied = page_shapes(&document(&from)).len();
    let mut w = window(blank(), 2, &desk, false);
    let before = document(&w);
    run_command(&mut w, "window.pasteSpecial", json!({"format": "shapes"}));
    settle(&mut w);
    let after = document(&w);
    check("shapes", &after, &Makes::Shapes(copied));
    assert!(page_shapes(&after).iter().any(|s| words_of(&after, s) == "Alpha"), "with their words");
    run_command(&mut w, "edit.undo", Value::Null);
    assert_eq!(document(&w), before, "one undo step");
}

/// Windows' own names, among them the bitmap that has no name elsewhere: what the read of each gives is pasted.
#[test]
fn the_formats_under_the_names_of_windows_are_read_and_pasted() {
    let mut unicode: Vec<u8> = "Alpha beta".encode_utf16().flat_map(u16::to_le_bytes).collect();
    unicode.extend([0, 0]);
    let marked = "<p>Alpha beta</p>";
    let head = |start: usize| {
        format!(
            "Version:0.9\r\nStartHTML:{start:08}\r\nEndHTML:{:08}\r\nStartFragment:{start:08}\r\nEndFragment:{:08}\r\n",
            start + marked.len(),
            start + marked.len()
        )
    };
    let html = format!("{}{marked}", head(head(0).len())).into_bytes();
    let cases: Vec<(&str, PasteFormat, Vec<u8>, Makes)> = vec![
        ("CF_DIB", PasteFormat::Bitmap, dib(), Makes::PngOfPixels),
        ("CF_ENHMETAFILE", PasteFormat::Emf, emf(), Makes::Picture(emf())),
        ("PNG", PasteFormat::Png, png(4, 2), Makes::Picture(png(4, 2))),
        ("HTML Format", PasteFormat::Html, html, Makes::Words("Alpha beta")),
        ("Rich Text Format", PasteFormat::Rtf, br"{\rtf1 Alpha beta}".to_vec(), Makes::Words("Alpha beta")),
        ("CF_UNICODETEXT", PasteFormat::Text, unicode, Makes::Words("Alpha beta")),
    ];
    for (name, format, bytes, makes) in &cases {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut clip = Clip::new(Platform::Windows, &[(name, bytes)]);
        let listed = list_formats_on(&mut clip, Platform::Windows, deadline).unwrap();
        assert_eq!(listed.formats, [*format], "{name}");
        let read = read_format_on(&mut clip, Platform::Windows, *format, Some(&listed.snapshot), deadline);
        let OneRead::Read(ShapesOffer::External(content)) = read else { panic!("{name}: {read:?}") };
        let mut s = Session::new();
        s.execute("file.new", &json!({})).unwrap();
        assert_eq!(s.receive_clipboard(ClipboardOffer::External(&content)).unwrap(), Received::External, "{name}");
        s.execute("edit.paste_external", &json!({"x": 3.0, "y": 4.0})).unwrap();
        check(name, s.document().unwrap(), makes);
    }
}

/// The names a paste reads a GIF by are `image/gif`, on Linux and as Windows registers it; a plain Paste takes the PNG beside one, since a GIF shows as a
/// placeholder.
#[test]
fn a_gif_is_taken_only_when_no_picture_that_is_drawn_is_beside_it() {
    let picture = png(96, 48);
    for (platform, name) in [(Platform::Unix, "image/gif"), (Platform::Windows, "image/gif")] {
        let mut clip = Clip::new(platform, &[(name, GIF)]);
        let listed = list_formats_on(&mut clip, platform, Instant::now() + Duration::from_secs(5)).unwrap();
        assert_eq!(listed.formats, [PasteFormat::Gif], "{platform:?}");
    }
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[("image/gif", GIF), ("image/png", &picture), (TEXT, b"Alpha")]);
    open_the_dialog(&mut w);
    let state = w.state().paste_special_state();
    assert_eq!(state["formats"], json!(["png", "gif", "text"]), "{state}");
    run_command(&mut w, "window.pasteSpecial", json!({"close": true}));
    plain_paste(&mut w);
    check("PNG beside GIF", &document(&w), &Makes::Picture(picture));
}

/// A GIF alone is pasted by a plain Paste, and the status bar says that it shows as a placeholder.
#[test]
fn a_gif_alone_is_pasted_and_said_to_show_as_a_placeholder() {
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[("image/gif", GIF)]);
    plain_paste(&mut w);
    check("GIF alone", &document(&w), &Makes::Picture(GIF.to_vec()));
    assert!(w.state().notice().is_some_and(|n| n.contains("placeholder")), "{:?}", w.state().notice());
}

/// The clipboard form of a scene of a rectangle holding the words "Alpha" and an ellipse beside it.
fn scene() -> String {
    let mut label = diacraft_testkit::scenejson::rect("t", 20., 15., 60., 20.);
    label["type"] = json!("text");
    label["text"] = json!("Alpha");
    label["containerId"] = json!("a");
    let mut ellipse = diacraft_testkit::scenejson::rect("b", 192., 0., 96., 48.);
    ellipse["type"] = json!("ellipse");
    let rectangle = diacraft_testkit::scenejson::rect("a", 0., 0., 96., 48.);
    json!({"type": "excalidraw/clipboard", "elements": [rectangle, label, ellipse], "files": {}}).to_string()
}

fn open_the_dialog(w: &mut Window) {
    send(w, key_event(Key::V, CTRL_ALT, false));
    send(w, released(Key::V, CTRL_ALT));
    settle(w);
}

fn plain_paste(w: &mut Window) {
    send(w, key_event(Key::V, Modifiers::COMMAND, false));
    send(w, released(Key::V, Modifiers::COMMAND));
    settle(w);
}

/// A scene copied in Excalidraw is text on the clipboard: a plain Paste makes its shapes, and Paste Special lists it under a caption of its own before the
/// text, which pastes the words.
#[test]
fn a_copied_scene_has_an_entry_of_its_own_beside_its_text() {
    let text = scene();
    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[(TEXT, text.as_bytes())]);
    let before = document(&w);

    plain_paste(&mut w);
    check("a plain Paste of a scene", &document(&w), &Makes::Shapes(3));
    run_command(&mut w, "edit.undo", Value::Null);
    assert_eq!(document(&w), before, "one undo step");

    open_the_dialog(&mut w);
    let state = w.state().paste_special_state();
    assert_eq!(state["formats"], json!(["excalidraw", "text"]), "{state}");
    assert_eq!(state["names"], json!(["Excalidraw Scene", "Unformatted Unicode Text"]), "{state}");
    assert_eq!(state["selected"], json!("excalidraw"), "{state}");
    assert_eq!(state["result"], json!("Pastes the scene as shapes you can edit."), "{state}");
    let ok = w.state().element("paste_special.ok").unwrap().rect.center();
    click(&mut w, ok);
    settle(&mut w);
    check("the scene's entry", &document(&w), &Makes::Shapes(3));
    run_command(&mut w, "edit.undo", Value::Null);

    run_command(&mut w, "window.pasteSpecial", json!({"format": "text"}));
    settle(&mut w);
    let doc = document(&w);
    let made = page_shapes(&doc);
    assert_eq!(made.len(), 1, "the words in a text box");
    assert_eq!(words_of(&doc, &made[0]), text);
    run_command(&mut w, "edit.undo", Value::Null);
    assert_eq!(document(&w), before);
}

/// The dialog's list reads the text to see whether it is a scene; the list made for the Paste menu reads nothing. A call that names the scene's format on a
/// clipboard with other text is refused.
#[test]
fn only_the_dialogs_list_reads_a_text_to_see_whether_it_is_a_scene() {
    let deadline = || Instant::now() + Duration::from_secs(5);
    // Windows' backend answers its UTF-16 text as UTF-8.
    let text = scene();
    let mut clip = Clip::new(Platform::Windows, &[("CF_UNICODETEXT", text.as_bytes())]);
    let listed = list_formats_on(&mut clip, Platform::Windows, deadline()).unwrap();
    assert_eq!((listed.formats, clip.asked.len()), (vec![PasteFormat::Text], 0));
    let listed = list_paste_formats_on(&mut clip, Platform::Windows, deadline()).unwrap();
    assert_eq!(listed.formats, [PasteFormat::Excalidraw, PasteFormat::Text]);
    assert_eq!(clip.asked.len(), 1, "the text alone");

    let desk = Shared::default();
    let mut w = window(blank(), 1, &desk, false);
    desk.lock().unwrap().other_program_puts(&[(TEXT, b"{\"type\":\"other\"}")]);
    run_command(&mut w, "window.pasteSpecial", json!({"format": "excalidraw"}));
    settle(&mut w);
    assert_eq!(page_shapes(&document(&w)).len(), 0, "nothing pasted");
    assert!(w.state().notice().is_some_and(|n| n.contains("Excalidraw Scene")), "{:?}", w.state().notice());
}
