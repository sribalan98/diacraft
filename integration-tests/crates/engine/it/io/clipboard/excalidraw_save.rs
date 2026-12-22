//! Save As, Save, Export and the copies of an Excalidraw scene: the commands, the file they write, and what the session is told.

use diacraft_engine::{EngineError, Session};
use diacraft_scenejson::Limits;
use serde_json::{Value, json};

use crate::support::native_common::{Dir, PINNED};
use crate::{blank_session, run};

fn parsed(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}

fn kinds(scene: &Value) -> Vec<&str> {
    scene["elements"].as_array().unwrap().iter().map(|e| e["type"].as_str().unwrap()).collect()
}

/// A session with the clock pinned and a page that shows a rectangle.
fn session() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    rectangle(&mut s, 1, 1.0);
    s
}

fn undo_steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().first_foreground_page().unwrap().id
}

/// Draws a rectangle on the `nth` page from 1, its left side at `x` in, → its `ID`.
fn rectangle(s: &mut Session, nth: usize, x: f64) -> u32 {
    let page = s.document().unwrap().page_numbered(nth).unwrap().id;
    let made = run(s, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[x, 1.0], [x + 1.0, 1.5]]}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// A session of two pages: a rectangle on the first, two on the second.
fn two_pages() -> (Session, u32, u32) {
    let mut s = session();
    let first = first_page(&s);
    let second = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    rectangle(&mut s, 2, 1.0);
    rectangle(&mut s, 2, 3.0);
    (s, first, second)
}

fn classes(answer: &Value) -> Vec<(String, u64)> {
    let notes = answer["written"]["notes"].as_array().unwrap();
    notes.iter().map(|note| (note["class"].as_str().unwrap().to_owned(), note["count"].as_u64().unwrap())).collect()
}

#[test]
fn save_as_writes_one_page_and_the_file_is_the_drawings_own() {
    let dir = Dir::new();
    let mut s = session();
    let path = dir.path("plan.Excalidraw");
    let saved = run(&mut s, "file.save_as", json!({"path": path}));
    assert_eq!((&saved["format"], &saved["variant"], &saved["kind"]), (&json!("excalidraw"), &json!("excalidraw"), &json!("drawing")));
    assert_eq!((&saved["pages"], &saved["elements"], &saved["dirty"]), (&json!(1), &json!(1), &json!(false)));
    assert_eq!(saved["written"]["name"], json!("plan.Excalidraw"));
    assert_eq!(classes(&saved), []);
    let file = dir.read("plan.Excalidraw");
    assert_eq!(saved["bytes"], json!(file.len()));
    assert_eq!(kinds(&parsed(&file)), ["rectangle"]);
    let status = run(&mut s, "file.status", json!({}));
    assert_eq!(status, json!({"dirty": false, "has_file": true, "format": "excalidraw", "variant": "excalidraw", "kind": "drawing"}));
    assert_eq!(s.source().unwrap().bytes(), b"", "no byte of the file is kept");

    // A Save writes it again, whole, from the drawing.
    rectangle(&mut s, 1, 4.0);
    assert!(s.is_dirty());
    run(&mut s, "file.save", json!({}));
    assert_eq!(kinds(&parsed(&dir.read("plan.Excalidraw"))), ["rectangle", "rectangle"]);
    assert!(!s.is_dirty());
    assert_eq!(dir.files(), ["plan.Excalidraw"], "nothing is left beside it");

    // And it opens, as a new drawing.
    let opened = run(&mut s, "file.open", json!({"path": path}));
    assert_eq!((&opened["file"]["variant"], &opened["imported"]["notes"]), (&json!("excalidraw"), &json!([])));
}

/// The page a Save As wrote is the one that every later Save writes, whatever page is first, and the first when it is gone.
#[test]
fn a_later_save_writes_the_page_that_save_as_wrote() {
    let dir = Dir::new();
    let (mut s, _, second) = two_pages();
    let path = dir.path("second.excalidraw");
    let saved = run(&mut s, "file.save_as", json!({"path": path, "page": second}));
    assert_eq!(saved["page"], json!({"id": second, "name": "Second"}));
    assert_eq!(kinds(&parsed(&dir.read("second.excalidraw"))).len(), 2);
    rectangle(&mut s, 2, 5.0);
    run(&mut s, "file.save", json!({}));
    assert_eq!(kinds(&parsed(&dir.read("second.excalidraw"))).len(), 3, "the second page again");

    run(&mut s, "page.delete", json!({"id": second}));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["page"]["id"], json!(first_page(&s)), "the first, when the page is gone");
    assert_eq!(kinds(&parsed(&dir.read("second.excalidraw"))).len(), 1);

    // A page that is not there is refused, and so is a page for a file that holds them all.
    let refused = s.execute("file.save_as", &json!({"path": dir.path("x.excalidraw"), "page": 4_000})).unwrap_err();
    assert!(matches!(refused, EngineError::BadParams { .. }), "{refused}");
    let refused = s.execute("file.save_as", &json!({"path": dir.path("x.vsdx"), "page": 1})).unwrap_err();
    assert!(refused.to_string().contains("`page` is for an .excalidraw file"), "{refused}");
    assert_eq!(dir.files(), ["second.excalidraw"]);
}

/// A drawing with a page that its file does not hold is not saved, however often it is: it is once those pages are deleted and it is saved again, or once another type holds them.
#[test]
fn a_drawing_stays_unsaved_while_the_file_lacks_a_page_of_it() {
    let dir = Dir::new();
    let (mut s, first, second) = two_pages();
    let saved = run(&mut s, "file.save_as", json!({"path": dir.path("a.excalidraw")}));
    assert_eq!(saved["dirty"], json!(true));
    assert_eq!(classes(&saved), [("excalidraw_write_pages_left_out".to_owned(), 1)]);
    assert!(s.is_dirty());
    assert_eq!(run(&mut s, "file.status", json!({}))["dirty"], json!(true));
    run(&mut s, "file.save", json!({}));
    assert!(s.is_dirty(), "a save again changes nothing of that");

    run(&mut s, "page.delete", json!({"id": second}));
    assert!(s.is_dirty(), "the change is not saved yet");
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!((&saved["dirty"], &saved["page"]["id"]), (&json!(false), &json!(first)));
    assert!(!s.is_dirty(), "the file holds every page there is");
    run(&mut s, "edit.undo", json!({}));
    assert!(s.is_dirty(), "the page is back");

    run(&mut s, "file.save_as", json!({"path": dir.path("a.diacraft")}));
    assert!(!s.is_dirty(), "a file that holds every page");
}

#[test]
fn an_export_is_a_copy_alone_or_inside_a_picture() {
    let dir = Dir::new();
    let (mut s, _, second) = two_pages();
    let before = (s.is_dirty(), s.path().map(std::path::Path::to_path_buf), undo_steps(&s));
    let scene = run(&mut s, "file.export", json!({"path": dir.path("a.excalidraw"), "page": second}));
    assert_eq!((&scene["format"], &scene["variant"], &scene["page"]["id"]), (&json!("excalidraw"), &json!("excalidraw"), &json!(second)));
    assert_eq!(classes(&scene), [("excalidraw_write_pages_left_out".to_owned(), 1)]);
    let text = dir.read("a.excalidraw");
    assert_eq!(kinds(&parsed(&text)).len(), 2);

    let png = run(&mut s, "file.export", json!({"path": dir.path("a.Excalidraw.PNG"), "page": second, "dpi": 48, "transparent": true}));
    assert_eq!(png["variant"], json!("excalidraw_png"));
    let file = dir.read("a.Excalidraw.PNG");
    let reader = png::Decoder::new(std::io::Cursor::new(&file)).read_info().unwrap();
    assert_eq!((json!(reader.info().width), json!(reader.info().height)), (png["width"].clone(), png["height"].clone()));
    // The first text of the picture, right after its header, is the scene's.
    assert_eq!((&file[12..16], &file[37..41]), (&b"IHDR"[..], &b"tEXt"[..]));
    assert_eq!(unpacked(&text_of_png(&file)), text);

    let svg = run(&mut s, "file.export", json!({"path": dir.path("a.excalidraw.svg"), "page": second, "text": "outlines"}));
    assert_eq!(svg["variant"], json!("excalidraw_svg"));
    let file = String::from_utf8(dir.read("a.excalidraw.svg")).unwrap();
    let payload = file.split_once("<!-- payload-start -->").unwrap().1.split_once("<!-- payload-end -->").unwrap().0;
    let envelope = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, payload.trim()).unwrap();
    assert_eq!(unpacked(&envelope), text);
    assert_eq!((s.is_dirty(), s.path().map(std::path::Path::to_path_buf), undo_steps(&s)), before, "a copy changes nothing");

    for (name, params, words) in [
        ("b.excalidraw", json!({"dpi": 96}), "`dpi` is for a picture"),
        ("b.excalidraw", json!({"transparent": true}), "`transparent` is for a picture"),
        ("b.excalidraw.svg", json!({"dpi": 96}), "`dpi` is for a PNG"),
        ("b.excalidraw.png", json!({"text": "text"}), "`text` is for an SVG"),
        ("b.excalidraw", json!({"compressed": true}), "`compressed` is for a .drawio file"),
    ] {
        let mut params = params;
        params["path"] = json!(dir.path(name));
        let refused = s.execute("file.export", &params).unwrap_err().to_string();
        assert!(refused.contains(words), "{refused}");
    }
    assert_eq!(dir.files().len(), 3, "{:?}", dir.files());
}

/// The text of the first `tEXt` chunk of a PNG, its keyword taken off, one byte to a character.
fn text_of_png(png: &[u8]) -> Vec<u8> {
    let mut at = 8;
    loop {
        let length = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        let (kind, data) = (&png[at + 4..at + 8], &png[at + 8..at + 8 + length]);
        if kind == b"tEXt" {
            let end = data.iter().position(|b| *b == 0).unwrap();
            assert_eq!(&data[..end], b"application/vnd.excalidraw+json");
            return data[end + 1..].to_vec();
        }
        at += 12 + length;
    }
}

/// The scene's text out of the envelope a picture carries it in, as the editor takes it: each byte of the envelope is a character, and each character of `encoded` a byte of a zlib stream.
fn unpacked(envelope: &[u8]) -> Vec<u8> {
    let text: String = envelope.iter().map(|b| char::from(*b)).collect();
    let envelope: Value = serde_json::from_str(&text).unwrap();
    assert_eq!((&envelope["version"], &envelope["encoding"], &envelope["compressed"]), (&json!("1"), &json!("bstring"), &json!(true)));
    let packed: Vec<u8> = envelope["encoded"].as_str().unwrap().chars().map(|c| u8::try_from(u32::from(c)).unwrap()).collect();
    assert_eq!((packed[0] & 15, u16::from_be_bytes([packed[0], packed[1]]) % 31), (8, 0), "a zlib stream");
    let held = diacraft_container::inflate::Limits { max_out: 8 << 20, ratio: None };
    diacraft_container::inflate::raw(&packed[2..packed.len() - 4], &held, &mut diacraft_container::Work::default()).unwrap()
}

/// A text of the drawing that looks like the end of the scene in an SVG does not end it.
#[test]
fn a_text_that_looks_like_the_payloads_end_does_not_end_it() {
    let dir = Dir::new();
    let mut s = session();
    let page = first_page(&s);
    let id = rectangle(&mut s, 1, 3.0);
    let text = "<!-- payload-end --> payload-type:application/vnd.excalidraw+json";
    run(&mut s, "shape.set_text", json!({"page": page, "id": id, "text": text}));
    run(&mut s, "file.export", json!({"path": dir.path("a.excalidraw")}));
    run(&mut s, "file.export", json!({"path": dir.path("a.excalidraw.svg")}));
    let svg = String::from_utf8(dir.read("a.excalidraw.svg")).unwrap();
    let at = svg.find("payload-type:application/vnd.excalidraw+json").unwrap();
    assert!(svg[..at].contains("<metadata>"), "the first is the scene's own");
    let payload = svg.split_once("<!-- payload-start -->").unwrap().1.split_once("<!-- payload-end -->").unwrap().0;
    let envelope = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, payload.trim()).unwrap();
    assert_eq!(unpacked(&envelope), dir.read("a.excalidraw"));
    assert!(!svg.split_once("</metadata>").unwrap().1.contains("<!-- payload-end"), "a text's own marks are escaped");
}

#[test]
fn the_selection_and_the_page_are_two_copies() {
    let mut s = session();
    let page = first_page(&s);
    let r = rectangle(&mut s, 1, 3.0);
    run(&mut s, "shape.set_text", json!({"page": page, "id": r, "text": "A"}));
    let e = rectangle(&mut s, 1, 6.0);
    let made = run(&mut s, "connector.add", json!({"page": page, "from": {"id": r}, "to": {"id": e}}));
    let arrow = made["id"].as_u64().unwrap();
    let before = (s.document().cloned(), undo_steps(&s));

    let copy = run(&mut s, "edit.copy_excalidraw", json!({"page": page, "ids": [arrow, r]}));
    let text = copy["text"].as_str().unwrap();
    assert!(!text.contains('\n'), "compact");
    let scene = parsed(text.as_bytes());
    let keys: Vec<&String> = scene.as_object().unwrap().keys().collect();
    assert_eq!(keys.len(), 3, "{keys:?}");
    assert_eq!((&scene["type"], &scene["files"]), (&json!("excalidraw/clipboard"), &json!({})));
    assert_eq!(kinds(&scene), ["rectangle", "text", "arrow"], "in the order of the page");
    let elements = scene["elements"].as_array().unwrap();
    assert_eq!(elements[2]["startBinding"]["elementId"], elements[0]["id"]);
    assert!(elements[2]["endBinding"].is_null());
    assert_eq!(classes(&copy), [("excalidraw_write_font_substituted".to_owned(), 1), ("excalidraw_write_glue_dropped".to_owned(), 1)]);
    let notes: Vec<&str> = copy["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert_eq!(notes[0], "The copy keeps how the shapes look. Formulas, master shapes, shape data and layers are not in it.");
    assert!(notes[1].starts_with("1 text was copied in another font: "), "{notes:?}");
    assert_eq!(notes[2], "1 connector end was copied unglued, because it was glued to something the file cannot hold.");
    let back = diacraft_scenejson::read(text.as_bytes(), &Limits::default()).unwrap();
    assert_eq!(back.report.form, diacraft_scenejson::Form::Clipboard);

    let whole = run(&mut s, "edit.copy_page_excalidraw", json!({"page": page}));
    let scene = parsed(whole["text"].as_str().unwrap().as_bytes());
    assert_eq!(kinds(&scene).iter().filter(|kind| **kind == "arrow").count(), 1);
    let arrow = scene["elements"].as_array().unwrap().iter().find(|e| e["type"] == "arrow").unwrap();
    assert!(arrow["startBinding"].is_object() && arrow["endBinding"].is_object());
    assert_eq!((s.document().cloned(), undo_steps(&s)), before, "a copy changes nothing");

    for ids in [json!({}), json!({"ids": []}), json!({"ids": null, "page": page})] {
        let refused = s.execute("edit.copy_excalidraw", &ids).unwrap_err().to_string();
        assert!(refused.contains("nothing is selected"), "{refused}");
    }
    let mut empty = blank_session();
    let refused = empty.execute("edit.copy_page_excalidraw", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("the page has no shapes to copy"), "{refused}");
}

#[test]
fn a_page_past_a_budget_of_the_reader_is_refused_and_nothing_is_written() {
    let dir = Dir::new();
    let mut s = session();
    for n in 0..10 {
        rectangle(&mut s, 1, 0.1 * f64::from(n));
    }
    let path = dir.write("there.excalidraw", b"as it was");
    let page = first_page(&s);
    let small = || Limits { max_elements: 10, ..Limits::default() };
    diacraft_engine::file::seams::with_scene_limits(small(), || {
        for (cmd, params) in
            [("file.save_as", json!({"path": path})), ("file.export", json!({"path": path})), ("edit.copy_page_excalidraw", json!({"page": page}))]
        {
            let refused = s.execute(cmd, &params).unwrap_err().to_string();
            assert!(refused.contains("this page is too big to save safely (scenejson_too_complex): "), "{refused}");
        }
    });
    assert_eq!(dir.read("there.excalidraw"), b"as it was");
    assert!(s.path().is_none() && dir.files().len() == 1);
    // What fits by every count may be more than the reader has memory for: it is read back before it is written.
    let little = Limits { max_live_bytes: 20_000, ..Limits::default() };
    let refused =
        diacraft_engine::file::seams::with_scene_limits(little, || s.execute("file.save_as", &json!({"path": path}))).unwrap_err().to_string();
    assert!(refused.contains("this page is too big to save safely (scenejson_out_of_memory): "), "{refused}");
    assert_eq!(dir.read("there.excalidraw"), b"as it was");
}

#[test]
fn a_stencil_is_not_saved_as_a_scene() {
    let dir = Dir::new();
    let mut s = session();
    run(&mut s, "file.save_as", json!({"path": dir.path("s.diacraft-stencil")}));
    assert!(!s.save_as_allows("excalidraw"));
    for (cmd, name) in [("file.save_as", "a.excalidraw"), ("file.export", "a.excalidraw"), ("file.export", "a.excalidraw.png")] {
        let refused = s.execute(cmd, &json!({"path": dir.path(name)})).unwrap_err().to_string();
        assert!(refused.contains("a stencil is not saved as an Excalidraw scene"), "{cmd} {name}: {refused}");
    }
    assert_eq!(dir.files(), ["s.diacraft-stencil"]);
}

#[test]
fn the_question_before_a_save_names_the_writer() {
    let dir = Dir::new();
    let mut s = session();
    let answer = run(&mut s, "file.check_compatibility", json!({"path": dir.path("a.excalidraw")}));
    assert_eq!((&answer["writer"], &answer["format"], &answer["variant"]), (&json!("excalidraw_model"), &json!("excalidraw"), &json!("excalidraw")));
    assert!(dir.files().is_empty());
    // A drawing whose own file is a scene is saved as any other type from the model, and its Save keeps the type.
    run(&mut s, "file.save_as", json!({"path": dir.path("a.excalidraw")}));
    for extension in ["diacraft", "vsdx", "odg", "drawio"] {
        assert!(s.save_as_allows(extension), "{extension}");
    }
    let refused = s.execute("file.save_as", &json!({"path": dir.path("a.excalidraw.png")})).unwrap_err().to_string();
    assert!(refused.contains("the file name must end in") && refused.contains(".excalidraw"), "a picture with a scene is an export: {refused}");
}
