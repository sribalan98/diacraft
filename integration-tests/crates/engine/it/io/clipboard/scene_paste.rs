//! A scene an editor copies (to 3 in `diacraft_engine::external`) pasted as shapes into the drawing
//! that is open: the text itself, HTML that holds it, what is refused, and what DiaCraft's own Copy as Excalidraw writes. Every scene here is written in code.

use diacraft_doc::{Document, ShapeType};
use diacraft_engine::external::{self, Content, Kind, MAX_SCENE_BYTES, Read};
use diacraft_testkit::scenejson::{mixed, rect};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, num};
use crate::io::clipboard::external_paste::{cf_html, content};
use crate::io::formats::drawiofile::drawio_paste::{paste, shapes_of, words_of};
use crate::{blank_session, run, snapshot};

/// One shape of a drawing: its box, its words and whether it is a line.
#[derive(Debug, PartialEq)]
struct Shown {
    line: bool,
    at: (i64, i64),
    size: (i64, i64),
    text: String,
}

/// The clipboard form of a scene's envelope: no version, source or editor state.
fn copied(elements: &[Value]) -> String {
    json!({"type": "excalidraw/clipboard", "elements": elements, "files": {}}).to_string()
}

/// A rectangle holding the words "Alpha", and an ellipse beside it.
fn pair() -> Vec<Value> {
    let mut label = rect("t", 20., 15., 60., 20.);
    label["type"] = json!("text");
    label["text"] = json!("Alpha");
    label["containerId"] = json!("a");
    let mut a = rect("a", 0., 0., 96., 48.);
    a["boundElements"] = json!([{"id": "t", "type": "text"}]);
    let mut b = rect("b", 192., 0., 96., 48.);
    b["type"] = json!("ellipse");
    vec![a, label, b]
}

fn refusal(kind: Kind, bytes: &[u8]) -> String {
    match external::read(kind, bytes) {
        Err(words) => words,
        other => panic!("{kind:?}: refused, got {other:?}"),
    }
}

fn texts(d: &Document, page: u32) -> Vec<String> {
    d.page(page).unwrap().shapes.iter().map(|s| words_of(d, page, s.id).trim().to_owned()).filter(|t| !t.is_empty()).collect()
}

fn html_of(text: &str) -> String {
    format!("<div>{}</div>", text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;"))
}

/// The clipboard form, a saved drawing's text and the interface's envelope, as plain text (UTF-8, and UTF-16 as Windows holds it), in HTML and in Windows'
/// `HTML Format`: each pastes the shapes in one undo step, never a text box of JSON.
#[test]
fn a_copied_scene_pastes_as_shapes_in_every_form() {
    let plain = copied(&pair());
    let saved = String::from_utf8(diacraft_testkit::scenejson::encoded(&pair())).unwrap();
    let interface = plain.replacen("excalidraw/clipboard", "excalidraw-api/clipboard", 1);
    let mut wide = vec![0xFF, 0xFE];
    wide.extend(plain.encode_utf16().flat_map(u16::to_le_bytes));
    wide.extend([0, 0]);
    let forms: [(&str, Kind, Vec<u8>); 7] = [
        ("copied", Kind::Text, plain.clone().into_bytes()),
        ("saved", Kind::Text, saved.into_bytes()),
        ("interface", Kind::Text, interface.into_bytes()),
        ("UTF-16", Kind::Text, wide),
        ("HTML", Kind::Html, html_of(&plain).into_bytes()),
        ("HTML Format", Kind::CfHtml, cf_html(&html_of(&plain), None, "\r\n")),
        ("an HTML item that is the text", Kind::Html, plain.clone().into_bytes()),
    ];
    for (form, kind, bytes) in forms {
        let mut s = blank_session();
        let before = snapshot(&s);
        let made = paste(&mut s, &shapes_of(kind, &bytes), json!({"x": 3.0, "y": 4.0}));
        let d = doc(&s);
        let shapes = &d.page(1).unwrap().shapes;
        assert_eq!(made.len(), 3, "{form}: the rectangle, its label and the ellipse");
        assert!(shapes.iter().all(|sh| sh.kind == ShapeType::Shape), "{form}: shapes to edit");
        assert_eq!(texts(d, 1), ["Alpha"], "{form}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{form}: one undo step");
    }
}

/// Every kind of element of the reader's own acceptance scene, pictures included, comes with its shapes and its notes.
#[test]
fn a_scene_keeps_its_pictures_and_says_what_it_approximated() {
    let mut scene: Value = serde_json::from_slice(&mixed()).unwrap();
    scene["type"] = json!("excalidraw/clipboard");
    let read = shapes_of(Kind::Text, scene.to_string().as_bytes());
    assert!(!read.notes.is_empty(), "the reader's notes are the paste's");
    let mut s = blank_session();
    paste(&mut s, &read, json!({"x": 5.0, "y": 5.0}));
    let pictures = doc(&s).page(1).unwrap().shapes.iter().filter(|sh| sh.kind == ShapeType::Foreign).count();
    assert_eq!(pictures, 3, "two PNG elements and one JPEG");
    assert!(doc(&s).pages.len() == 1, "no page of the scene's colour is added");
    assert!(read.notes.iter().all(|note| !note.contains("page background")), "{:?}", read.notes);
}

/// Text that only looks like JSON, or JSON of another kind, is the text it is.
#[test]
fn text_that_is_no_scene_pastes_as_text() {
    for text in [
        r#"{"type":"excalidrawlib","libraryItems":[]}"#,
        r#"{"type":"other","elements":[]}"#,
        r#"{"elements":[]}"#,
        r#"[{"type":"excalidraw/clipboard"}]"#,
        r#"see {"type":"excalidraw/clipboard"} above"#,
        "{ not json",
    ] {
        assert_eq!(content(Kind::Text, text.as_bytes()), Content::Text(text.into()), "{text}");
    }
}

/// A claimed text the reader refuses ends the paste in words that hold none of its content, and is never pasted as JSON.
#[test]
fn a_broken_scene_is_refused_and_never_pasted_as_text() {
    let secret = r#"{"type":"excalidraw/clipboard","elements":[{"id":"Secret","type":"rectangle","x":0,"#;
    for (kind, bytes) in [(Kind::Text, secret.as_bytes().to_vec()), (Kind::Html, html_of(secret).into_bytes())] {
        let words = refusal(kind, &bytes);
        assert!(words.contains("scene") && words.contains("scenejson_malformed"), "{kind:?}: {words}");
        assert!(!words.contains("Secret"), "{kind:?}: the words hold content: {words}");
    }
    let far = copied(&[rect("a", 2_000_000., 0., 10., 10.)]);
    assert!(refusal(Kind::Text, far.as_bytes()).contains("scenejson_bad_number"));
    assert_eq!(external::read(Kind::Text, copied(&[]).as_bytes()), Ok(Read::Nothing(Some("the scene on the clipboard holds no shapes".to_owned()))));
}

#[test]
fn a_scene_past_its_budgets_is_refused() {
    let mut big = copied(&pair()).into_bytes();
    big.resize(MAX_SCENE_BYTES + 1, b' ');
    assert!(refusal(Kind::Text, &big).contains("MiB"));
    let many: Vec<Value> = (0..=diacraft_engine::draw::MAX_COPY_SHAPES).map(|i| rect(&format!("r{i}"), 0., 0., 10., 10.)).collect();
    let words = refusal(Kind::Text, copied(&many).as_bytes());
    assert!(words.contains("scenejson"), "{words}");
    let deep = format!("{}{}", r#"{"type":"excalidraw/clipboard","elements":"#, "[".repeat(100));
    assert!(refusal(Kind::Text, deep.as_bytes()).contains("scenejson"));
}

/// A person who chooses the text itself gets the words of the scene, and a diagram is still its shapes.
#[test]
fn the_words_of_a_scene_are_read_on_request() {
    let text = copied(&pair());
    assert_eq!(
        external::read_words(text.as_bytes()).map(|read| matches!(read, Read::Content(e) if matches!(&e.content, Content::Text(t) if **t == *text))),
        Ok(true)
    );
    let diagram = "<mxGraphModel><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/><mxCell id=\"2\" vertex=\"1\" parent=\"1\"><mxGeometry width=\"10\" height=\"10\" as=\"geometry\"/></mxCell></root></mxGraphModel>";
    assert!(matches!(external::read_words(diagram.as_bytes()), Ok(Read::Content(e)) if matches!(e.content, Content::Shapes(_))));
    assert!(external::is_scene(text.as_bytes()));
}

/// Every shape of page 1, its place taken from the lowest corner of them all, to a hundredth of an inch.
#[expect(clippy::cast_possible_truncation, reason = "a place or size rounded to hundredths fits i64")]
fn shown(d: &Document) -> Vec<Shown> {
    let page = d.page(1).unwrap();
    let hundredths = |v: f64| (v * 100.0).round() as i64;
    let mut out: Vec<Shown> = page
        .shapes
        .iter()
        .map(|sh| {
            let line = sh.sheet.cells.get("BeginX").is_some();
            let (w, h) = (num(d, sh.id, "Width"), num(d, sh.id, "Height"));
            let at = (num(d, sh.id, "PinX"), num(d, sh.id, "PinY"));
            Shown {
                line,
                at: (hundredths(at.0), hundredths(at.1)),
                size: (hundredths(w), hundredths(h)),
                text: words_of(d, 1, sh.id).trim().to_owned(),
            }
        })
        .collect();
    let (left, bottom) = out.iter().fold((i64::MAX, i64::MAX), |(x, y), s| (x.min(s.at.0), y.min(s.at.1)));
    for s in &mut out {
        s.at = (s.at.0 - left, s.at.1 - bottom);
    }
    out
}

/// What DiaCraft writes by Copy as Excalidraw pastes back as the same shapes, glued as they were.
#[test]
fn what_copy_as_excalidraw_writes_pastes_back_as_the_same_shapes() {
    let mut from = blank_session();
    let rectangle = run(&mut from, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 6.0], [3.0, 7.0]]}))["id"].as_u64().unwrap();
    let ellipse = run(&mut from, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[5.0, 6.0], [6.0, 7.0]]}))["id"].as_u64().unwrap();
    run(&mut from, "connector.add", json!({"page": 1, "from": {"id": rectangle}, "to": {"id": ellipse}}));
    let text = run(&mut from, "edit.copy_page_excalidraw", json!({"page": 1}))["text"].as_str().unwrap().to_owned();

    let mut to = blank_session();
    let made = paste(&mut to, &shapes_of(Kind::Text, text.as_bytes()), json!({"x": 4.0, "y": 4.0}));
    assert_eq!(made.len(), 3);
    let (mut want, mut got) = (shown(doc(&from)), shown(doc(&to)));
    let key = |s: &Shown| (s.line, s.at);
    want.sort_by_key(key);
    got.sort_by_key(key);
    assert_eq!(got, want);
    let page = doc(&to).page(1).unwrap();
    let connector = page.shapes.iter().find(|sh| sh.sheet.cells.get("BeginX").is_some()).unwrap().id;
    let glued: Vec<u32> = page.connects.iter().filter(|c| c.from_sheet == connector).map(|c| c.to_sheet).collect();
    assert_eq!(glued.len(), 2, "both ends glued: {:?}", page.connects);
    assert!(made.iter().filter(|id| **id != connector).all(|id| glued.contains(id)));
}
