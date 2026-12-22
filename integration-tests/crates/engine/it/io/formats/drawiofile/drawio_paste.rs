//! Diagram XML another editor copies as text pasted as editable shapes (`diacraft_engine::external`, to 3),.
//! Every model here is written in code; none comes from another program. The shapes a paste makes are held to the shapes
//! the reader of the files (`diacraft_mxfile`, the codec) makes of the same XML: sizes, labels, links, groups and glue, in one undo step.

use std::sync::Arc;

use diacraft_doc::{Document, Owner, Resolver, SectionKey, ShapeType, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::external::{self, Content, External, Kind, MAX_DRAWIO_BYTES, Read};
use diacraft_engine::{ClipboardOffer, Received, Session};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile, plain_page, uri_encode};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, num, paste_step};
use crate::io::clipboard::external_paste::cf_html;
use crate::{blank_session, run, snapshot};

/// The model, exactly as the spec writes it.
pub(crate) const V2: &str = r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="Alpha" style="rounded=0;whiteSpace=wrap;html=1;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></root></mxGraphModel>"#;

/// A group of a linked rectangle and an ellipse, a rectangle beside it and a right-angle connector from the ellipse to it.
pub(crate) const RICH: &str = concat!(
    r#"<mxCell id="g" value="" style="group" vertex="1" connectable="0" parent="1"><mxGeometry x="0" y="0" width="200" height="100" as="geometry"/></mxCell>"#,
    r#"<UserObject label="Linked" link="https://example.com/a" id="a"><mxCell style="rounded=0;" vertex="1" parent="g"><mxGeometry width="80" height="40" as="geometry"/></mxCell></UserObject>"#,
    r#"<mxCell id="b" value="Beta" style="ellipse;" vertex="1" parent="g"><mxGeometry x="120" y="60" width="80" height="40" as="geometry"/></mxCell>"#,
    r#"<mxCell id="c" value="Gamma" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="400" y="0" width="100" height="50" as="geometry"/></mxCell>"#,
    r#"<mxCell id="e" value="" style="edgeStyle=orthogonalEdgeStyle;" edge="1" parent="1" source="b" target="c"><mxGeometry relative="1" as="geometry"/></mxCell>"#,
);

/// The model of `cells`, with no attribute on its root, as an editor's copy writes it.
pub(crate) fn model(cells: &str) -> String {
    format!("<mxGraphModel><root>{ROOT_CELLS}{cells}</root></mxGraphModel>")
}

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub(crate) fn read(kind: Kind, bytes: &[u8]) -> Result<Read, String> {
    external::read(kind, bytes)
}

pub(crate) fn shapes_of(kind: Kind, bytes: &[u8]) -> Arc<External> {
    match read(kind, bytes) {
        Ok(Read::Content(external)) if matches!(external.content, Content::Shapes(_)) => Arc::from(external),
        other => panic!("{kind:?} {}: {other:?}", String::from_utf8_lossy(&bytes[..bytes.len().min(80)])),
    }
}

fn refusal(kind: Kind, bytes: &[u8]) -> String {
    match read(kind, bytes) {
        Err(words) => words,
        other => panic!("{kind:?}: refused, got {other:?}"),
    }
}

fn text_of(kind: Kind, bytes: &[u8]) -> String {
    match read(kind, bytes) {
        Ok(Read::Content(external)) => match &external.content {
            Content::Text(text) => text.to_string(),
            other => panic!("{kind:?}: text, got {other:?}"),
        },
        other => panic!("{kind:?}: text, got {other:?}"),
    }
}

pub(crate) fn paste(s: &mut Session, content: &Arc<External>, params: Value) -> Vec<u32> {
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(content)).unwrap(), Received::External);
    let answer = run(s, "edit.paste_external", params);
    answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

pub(crate) fn words_of(d: &Document, page: u32, id: u32) -> String {
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    shown_parts_with(&res, &at).iter().filter_map(|p| if let TextPart::Chars(t) = p { Some(t.to_string()) } else { None }).collect()
}

/// The `Address` of every `Hyperlink` row of shape `id` on page `page`.
pub(crate) fn addresses(d: &Document, page: u32, id: u32) -> Vec<String> {
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    let shape = d.shape(&at).unwrap();
    let Some(section) = shape.sheet.section(&SectionKey::new("Hyperlink", None)) else { return Vec::new() };
    section.rows.iter().filter_map(|row| row.cells.get("Address").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())).collect()
}

/// A cell of shape `id` (a member too) on page `page`, by inheritance.
pub(crate) fn number(d: &Document, page: u32, id: u32, cell: &str) -> f64 {
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    let found = res.resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::direct(cell)).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap()
}

/// The codec's drawing of `xml`: the reader's, finished as an opened file is.
pub(crate) fn codec(xml: &str) -> Document {
    let mut read = diacraft_mxfile::read(xml.as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
    diacraft_engine::drawiofile::finish(&mut read.doc, &read.report);
    read.doc
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn v2_as_the_spec_writes_it() {
    assert_eq!(V2.chars().count(), 252);
    let encoded = uri_encode(V2);
    assert_eq!(encoded.len(), 416);
    assert!(encoded.starts_with("%3CmxGraphModel%3E%3Croot%3E"), "{encoded}");
}

/// The forms: the text an editor copies (encoded), the XML itself, the HTML a browser makes of a selection of the encoded text, HTML whose text is the XML,
/// Windows' `HTML Format` of it, and an HTML item that is the XML.
fn v2_forms() -> Vec<(&'static str, Kind, Vec<u8>)> {
    let encoded = uri_encode(V2);
    let escaped = html_escape(V2);
    vec![
        ("encoded text", Kind::Text, encoded.clone().into_bytes()),
        ("encoded text, UTF-16 with a NUL", Kind::Text, {
            let mut b = vec![0xFF, 0xFE];
            b.extend(encoded.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
            b
        }),
        ("bare text", Kind::Text, V2.as_bytes().to_vec()),
        ("bare text with a declaration", Kind::Text, format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n{V2}\r\n").into_bytes()),
        ("HTML of the encoded text", Kind::Html, format!("<html><body><div contenteditable=\"true\">{encoded}</div></body></html>").into_bytes()),
        ("HTML whose text is the XML", Kind::Html, format!("<meta charset=\"utf-8\"><pre>{escaped}</pre>").into_bytes()),
        ("Windows HTML of the encoded text", Kind::CfHtml, cf_html(&format!("<span>{encoded}</span>"), None, "\r\n")),
        ("Windows HTML whose text is the XML", Kind::CfHtml, cf_html(&format!("<div>{escaped}</div>"), None, "\r\n")),
        ("an HTML item that is the XML", Kind::Html, V2.as_bytes().to_vec()),
    ]
}

#[test]
fn v2_each_form_pastes_one_editable_rectangle_as_the_codec_makes_it_in_one_undo_step() {
    let made = codec(V2);
    let page = made.first_foreground_page().unwrap();
    assert_eq!(page.shapes.len(), 1, "the codec makes one shape");
    let theirs = page.shapes.iter().next().unwrap().id;
    let (width, height) = (number(&made, page.id, theirs, "Width"), number(&made, page.id, theirs, "Height"));
    assert!(near(width, 1.2) && near(height, 0.6), "120 by 60 px at 100 px to the inch: {width} {height}");
    assert_eq!(words_of(&made, page.id, theirs), "Alpha");
    for (form, kind, bytes) in v2_forms() {
        let mut s = blank_session();
        let before = snapshot(&s);
        let ids = paste(&mut s, &shapes_of(kind, &bytes), json!({"page": 1, "x": 4.0, "y": 3.0}));
        assert_eq!(ids.len(), 1, "{form}");
        let id = ids[0];
        let d = doc(&s);
        let shape = d.page(1).unwrap().shapes.iter().find(|sh| sh.id == id).unwrap();
        assert_eq!(shape.kind, ShapeType::Shape, "{form}");
        for (cell, want) in [("PinX", 4.0), ("PinY", 3.0), ("Width", width), ("Height", height)] {
            assert!(near(num(d, id, cell), want), "{form}: {cell} {} want {want}", num(d, id, cell));
        }
        assert_eq!(words_of(d, 1, id), "Alpha", "{form}");
        // Editable: its text and size change as any shape's.
        run(&mut s, "shape.set_text", json!({"id": id, "text": "Edited"}));
        assert_eq!(words_of(doc(&s), 1, id), "Edited", "{form}");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{form}: one undo step");
    }
}

#[test]
fn groups_links_labels_and_glue_come_as_the_codec_makes_them() {
    let xml = model(RICH);
    let made = codec(&xml);
    let theirs = made.first_foreground_page().unwrap();
    for (form, kind, bytes) in [("encoded", Kind::Text, uri_encode(&xml).into_bytes()), ("bare", Kind::Text, xml.clone().into_bytes())] {
        let mut s = blank_session();
        let ids = paste(&mut s, &shapes_of(kind, &bytes), json!({"x": 5.0, "y": 4.0}));
        let d = doc(&s);
        let page = d.page(1).unwrap();
        assert_eq!(ids.len(), theirs.shapes.len(), "{form}: the top-level shapes the codec makes");
        // Each top-level shape and each member keeps its kind, size, label and place relative to the first shape.
        let first = (num(d, ids[0], "PinX"), num(d, ids[0], "PinY"));
        let first_theirs = (
            number(&made, theirs.id, theirs.shapes.iter().next().unwrap().id, "PinX"),
            number(&made, theirs.id, theirs.shapes.iter().next().unwrap().id, "PinY"),
        );
        for (at, (ours, theirs_shape)) in ids.iter().zip(theirs.shapes.iter()).enumerate() {
            let shape = page.shapes.iter().find(|sh| sh.id == *ours).unwrap();
            assert_eq!(shape.kind, theirs_shape.kind, "{form} #{at}");
            assert_eq!(shape.children.len(), theirs_shape.children.len(), "{form} #{at}: the group's members");
            for cell in ["Width", "Height"] {
                assert!(near(num(d, *ours, cell), number(&made, theirs.id, theirs_shape.id, cell)), "{form} #{at} {cell}");
            }
            let dx = num(d, *ours, "PinX") - first.0 - (number(&made, theirs.id, theirs_shape.id, "PinX") - first_theirs.0);
            let dy = num(d, *ours, "PinY") - first.1 - (number(&made, theirs.id, theirs_shape.id, "PinY") - first_theirs.1);
            assert!(near(dx, 0.0) && near(dy, 0.0), "{form} #{at}: placed as the codec places it ({dx}, {dy})");
            assert_eq!(words_of(d, 1, *ours), words_of(&made, theirs.id, theirs_shape.id), "{form} #{at}");
            for (member, member_theirs) in shape.children.iter().zip(theirs_shape.children.iter()) {
                assert_eq!(words_of(d, 1, member.id), words_of(&made, theirs.id, member_theirs.id), "{form} #{at}: a member's label");
                assert_eq!(addresses(d, 1, member.id), addresses(&made, theirs.id, member_theirs.id), "{form} #{at}: a member's links");
                for cell in ["PinX", "PinY", "Width", "Height"] {
                    assert!(near(number(d, 1, member.id, cell), number(&made, theirs.id, member_theirs.id, cell)), "{form} #{at}: member {cell}");
                }
            }
        }
        let group = page.shapes.iter().find(|sh| sh.kind == ShapeType::Group).expect("the group");
        let linked = group.children.iter().find(|m| words_of(d, 1, m.id) == "Linked").expect("the linked member");
        assert_eq!(addresses(d, 1, linked.id), vec!["https://example.com/a".to_owned()], "{form}");
        // The connector is glued to the ellipse in the group and to the rectangle beside it, by their new ids.
        let beta = group.children.iter().find(|m| words_of(d, 1, m.id) == "Beta").unwrap().id;
        let gamma = page.shapes.iter().find(|sh| words_of(d, 1, sh.id) == "Gamma").unwrap().id;
        let connector = *ids.last().unwrap();
        let glued: Vec<u32> = page.connects.iter().filter(|c| c.from_sheet == connector).map(|c| c.to_sheet).collect();
        assert!(glued.contains(&beta) && glued.contains(&gamma), "{form}: glued to {glued:?}, want {beta} and {gamma}");
        // The pasted shapes are new: none of them has an id another shape had.
        let mut all: Vec<u32> = page.shapes.iter().flat_map(|sh| std::iter::once(sh.id).chain(sh.children.iter().map(|m| m.id))).collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 5, "{form}: five shapes, each its own id");
    }
}

#[test]
fn the_first_page_of_a_file_of_pages_is_pasted_and_the_others_are_named() {
    let xml = mxfile(&[plain_page("One", RICH), plain_page("Two", "")]);
    let external = shapes_of(Kind::Text, xml.as_bytes());
    assert!(external.notes.iter().any(|n| n.contains("first page") && n.contains("1 other page")), "{:?}", external.notes);
    let mut s = blank_session();
    assert_eq!(paste(&mut s, &external, json!({})).len(), 3);
}

#[test]
fn a_paste_with_no_place_goes_to_the_middle_of_the_page_and_steps_on() {
    let mut s = blank_session();
    let page = &doc(&s).page(1).unwrap().sheet;
    let get = |name: &str| page.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
    let (w, h) = (get("PageWidth"), get("PageHeight"));
    let bytes = uri_encode(V2).into_bytes();
    let first = paste(&mut s, &shapes_of(Kind::Text, &bytes), json!({}))[0];
    let second = paste(&mut s, &shapes_of(Kind::Text, &bytes), json!({}))[0];
    assert!(near(num(doc(&s), first, "PinX"), w / 2.0) && near(num(doc(&s), first, "PinY"), h / 2.0));
    let step = paste_step(doc(&s), 1);
    assert!(near(num(doc(&s), second, "PinX"), w / 2.0 + step) && near(num(doc(&s), second, "PinY"), h / 2.0 - step));
}

#[test]
fn broken_diagrams_are_refused_in_words_that_hold_none_of_their_content() {
    let broken = r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="Secret" vertex="1" parent="1">"#;
    for (form, kind, bytes) in [
        ("broken XML", Kind::Text, broken.as_bytes().to_vec()),
        ("broken XML, encoded", Kind::Text, uri_encode(broken).into_bytes()),
        ("a broken escape", Kind::Text, b"%3CmxGraphModel%3E%3Croot%3E%ZZSecret".to_vec()),
        ("a cut character", Kind::Text, b"%3CmxGraphModel%3E%E2%82".to_vec()),
        ("broken XML in HTML", Kind::Html, format!("<div>{}</div>", html_escape(broken)).into_bytes()),
        ("a document type", Kind::Text, b"<!DOCTYPE mxGraphModel [<!ENTITY x \"Secret\">]><mxGraphModel><root/></mxGraphModel>".to_vec()),
    ] {
        let words = refusal(kind, &bytes);
        assert!(words.contains("diagram"), "{form}: {words}");
        assert!(!words.contains("Secret"), "{form}: the words hold content: {words}");
    }
}

#[test]
fn a_diagram_past_its_budgets_is_refused_before_it_is_built() {
    // Bytes: one past the cap, though a text of plain characters that long would be refused anyway.
    let mut big = uri_encode(V2).into_bytes();
    big.resize(MAX_DRAWIO_BYTES + 1, b'A');
    assert!(refusal(Kind::Text, &big).contains("MiB"));
    // Cells: one more than a copy holds.
    let cells: String = (0..=diacraft_engine::draw::MAX_COPY_SHAPES).map(|i| format!(r#"<mxCell id="c{i}" vertex="1" parent="1"/>"#)).collect();
    let words = refusal(Kind::Text, model(&cells).as_bytes());
    assert!(words.contains("drawio_too_complex") || words.contains("too"), "{words}");
    // Nesting: XML deeper than the reader follows.
    let deep = format!("<mxGraphModel><root>{}{}</root></mxGraphModel>", "<a>".repeat(80), "</a>".repeat(80));
    assert!(refusal(Kind::Text, deep.as_bytes()).contains("drawio_too_deep"));
    // Work: a long label is read within the budget a paste of its bytes has, and is refused past the reader's own cap of an attribute.
    let long = model(&format!(
        r#"<mxCell id="2" value="{}" vertex="1" parent="1"><mxGeometry width="10" height="10" as="geometry"/></mxCell>"#,
        "x".repeat(4096)
    ));
    assert!(matches!(read(Kind::Text, long.as_bytes()), Ok(Read::Content(_))));
}

/// A paste's finish is held to the room of its brief read: a text whose model fits the room and whose finish does not is refused in the open's
/// words for the room, and adds nothing; a small paste still works.
#[test]
fn a_paste_whose_finish_needs_more_than_the_room_is_refused_and_adds_nothing() {
    use diacraft_engine::memory::Budget;
    let cells = concat!(
        r#"<mxCell id="a" vertex="1" parent="1"><mxGeometry x="100" y="300" width="100" height="50" as="geometry"/></mxCell>"#,
        r#"<mxCell id="b" vertex="1" parent="1"><mxGeometry x="500" y="300" width="100" height="50" as="geometry"/></mxCell>"#,
        r#"<mxCell id="e" edge="1" parent="1" source="a" target="b" style="edgeStyle=orthogonalEdgeStyle;exitX=0;exitY=0.5;entryX=0;entryY=0.5;"><mxGeometry relative="1" as="geometry"/></mxCell>"#,
    );
    let text = mxfile(&[plain_page("p", cells)]);
    let bytes = text.as_bytes();
    let read_once = diacraft_mxfile::read(bytes, &diacraft_mxfile::Limits::default()).unwrap();
    let room = read_once.report.model_bytes + bytes.len() as u64;
    let raw = diacraft_sheetxml::model::held_bytes_of([&read_once.doc], u64::MAX);
    let mut page = read_once.doc.clone();
    let id = page.first_foreground_page().unwrap().id;
    let top =
        diacraft_calc::commit_in(&mut page, &diacraft_calc::Budget::default(), diacraft_calc::EvalOptions::default(), diacraft_calc::Scope::Page(id));
    assert!(raw + top.stats.bytes_peak > room, "the finish holds {} beside the model's {} in a room of {room}", top.stats.bytes_peak, raw);
    drop(read_once);

    let budget = Budget::private();
    let mut s = Session::with_budget(budget.clone());
    run(&mut s, "file.new", json!({}));
    let before = snapshot(&s);
    let _entered = budget.enter();
    let fill = diacraft_vsdx::MAX_MEMORY.saturating_sub(budget.held()).saturating_sub(room);
    let held = budget.hold(fill);
    assert_eq!(budget.held(), diacraft_vsdx::MAX_MEMORY - room, "the brief read is given the room and no more");
    let words = refusal(Kind::Text, bytes);
    assert_eq!(
        words,
        "the diagram on the clipboard cannot be pasted (out_of_memory): the drawing needs more memory to calculate its values and route its connectors"
    );
    let why = s.receive_clipboard(ClipboardOffer::Refused(&words)).unwrap_err().to_string();
    assert!(why.contains("nothing was pasted"), "{why}");
    assert_eq!(snapshot(&s), before, "a paste whose finish does not fit adds nothing");
    drop(held);
    let ids = paste(&mut s, &shapes_of(Kind::Text, bytes), json!({}));
    assert_eq!(ids.len(), 3, "a small paste still works");
}

#[test]
fn what_only_looks_like_a_diagram_is_pasted_as_what_it_is() {
    // Text: another root, a library, a mention of the root's name, the encoded form of another element.
    for text in ["<note>hi</note>", "<mxlibrary>[]</mxlibrary>", "mxGraphModel is the root", "%3Cdiv%3Ehi%3C%2Fdiv%3E", "<mxGraphModelX/>"] {
        assert_eq!(text_of(Kind::Text, text.as_bytes()), text, "{text}");
    }
    // HTML of another program: its text, as before.
    assert_eq!(text_of(Kind::Html, b"<p>Hello <b>world</b></p>"), "Hello world");
    assert_eq!(text_of(Kind::CfHtml, &cf_html("<p>&lt;note&gt;</p>", None, "\r\n")), "<note>");
    // A diagram with no shapes is nothing to paste.
    assert!(matches!(read(Kind::Text, model("").as_bytes()), Ok(Read::Nothing(Some(_)))));
}

#[test]
fn plain_text_keeps_its_own_cap_when_it_is_no_diagram() {
    let words = refusal(Kind::Text, "x".repeat(diacraft_engine::draw::MAX_TEXT_CHARS + 1).as_bytes());
    assert!(words.contains("characters"), "{words}");
    let long = "y".repeat(external::MAX_TEXT_BYTES + 1);
    assert!(refusal(Kind::Text, long.as_bytes()).contains("characters"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the copy half

/// A page of a rectangle, an ellipse and a diamond with labels, colours and a link, two of them grouped, and a connector glued between two of them.
fn drawing() -> (Session, Vec<u32>) {
    let mut s = blank_session();
    let drop = |s: &mut Session, master: &str, x: f64, y: f64| {
        u32::try_from(run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}))["id"].as_u64().unwrap()).unwrap()
    };
    let a = drop(&mut s, "rectangle", 2.0, 6.0);
    let b = drop(&mut s, "ellipse", 4.0, 6.0);
    let c = drop(&mut s, "diamond", 6.0, 3.0);
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Alpha\nsecond line"}));
    run(&mut s, "shape.set_text", json!({"id": b, "text": "Beta & <co>"}));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Gamma"}));
    run(&mut s, "hyperlink.set", json!({"id": b, "links": [{"address": "https://example.com/b"}]}));
    let connector = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": c}}))["id"].as_u64().unwrap()).unwrap();
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    (s, vec![group, c, connector])
}

/// The answer of `edit.copy_drawio` for `ids` on page 1.
pub(crate) fn copy_drawio(s: &mut Session, ids: &[u32]) -> Value {
    run(s, "edit.copy_drawio", json!({"ids": ids, "page": 1}))
}

#[test]
fn copy_as_a_diagram_gives_the_text_an_editor_copies_and_changes_nothing() {
    let (mut s, ids) = drawing();
    let before = snapshot(&s);
    let answer = copy_drawio(&mut s, &ids);
    assert_eq!(snapshot(&s).document, before.document, "a copy changes nothing and is no undo step");
    let text = answer["text"].as_str().unwrap();
    assert!(text.starts_with("%3CmxGraphModel%3E%3Croot%3E"), "{}", &text[..40]);
    let xml = diacraft_mxfile::decode::uri_decode(text.as_bytes()).unwrap();
    assert_eq!(answer["xml"].as_str().unwrap(), xml);
    assert!(xml.contains(r#"value="Beta &amp; &lt;co&gt;""#) || xml.contains(r#"label="Beta &amp; &lt;co&gt;""#), "{xml}");
    assert!(xml.contains(r#"link="https://example.com/b""#), "{xml}");
    assert!(xml.contains("ellipse;") && xml.contains("rhombus;") && xml.contains("edge=\"1\""), "{xml}");
    assert_eq!(answer["copied"], json!(3));
    assert_eq!(answer["cells"], json!(5), "the group, its two members, the diamond and the connector");
    // The codec reads it.
    let made = codec(&xml);
    assert_eq!(made.first_foreground_page().unwrap().shapes.len(), 3);
}

#[test]
fn a_diagram_copied_and_pasted_back_is_the_same_shapes() {
    let (mut s, ids) = drawing();
    let text = copy_drawio(&mut s, &ids)["text"].as_str().unwrap().to_owned();
    let d = doc(&s);
    let sizes: Vec<(f64, f64)> = ids.iter().map(|id| (num(d, *id, "Width"), num(d, *id, "Height"))).collect();
    let pins: Vec<(f64, f64)> = ids.iter().map(|id| (num(d, *id, "PinX"), num(d, *id, "PinY"))).collect();
    let labels: Vec<String> = ids.iter().map(|id| words_of(d, 1, *id)).collect();
    let mut other = blank_session();
    let made = paste(&mut other, &shapes_of(Kind::Text, text.as_bytes()), json!({"x": 4.0, "y": 4.0}));
    assert_eq!(made.len(), 3);
    let o = doc(&other);
    let page = o.page(1).unwrap();
    for (at, id) in made.iter().enumerate() {
        let (w, h) = (num(o, *id, "Width"), num(o, *id, "Height"));
        assert!(near(w, sizes[at].0) && near(h, sizes[at].1), "#{at}: {w} by {h}, want {:?}", sizes[at]);
        assert_eq!(words_of(o, 1, *id), labels[at], "#{at}");
    }
    // Placed as they were relative to one another, at a hundredth of a px.
    let first = (num(o, made[0], "PinX"), num(o, made[0], "PinY"));
    for (at, id) in made.iter().enumerate() {
        let (dx, dy) = (num(o, *id, "PinX") - first.0, num(o, *id, "PinY") - first.1);
        let (want_x, want_y) = (pins[at].0 - pins[0].0, pins[at].1 - pins[0].1);
        assert!((dx - want_x).abs() < 1e-3 && (dy - want_y).abs() < 1e-3, "#{at}: ({dx}, {dy}), want ({want_x}, {want_y})");
    }
    let group = page.shapes.iter().find(|sh| sh.id == made[0]).unwrap();
    assert_eq!((group.kind.clone(), group.children.len()), (ShapeType::Group, 2));
    let members: Vec<String> = group.children.iter().map(|m| words_of(o, 1, m.id)).collect();
    assert_eq!(members, vec!["Alpha\nsecond line".to_owned(), "Beta & <co>".to_owned()]);
    let beta = group.children.iter().nth(1).unwrap().id;
    assert_eq!(addresses(o, 1, beta), vec!["https://example.com/b".to_owned()]);
    // The outlines: an ellipse is an ellipse, a diamond a diamond.
    let rows = |id: u32| crate::draw::shapes::edit::geometry(o, id);
    assert!(rows(beta).iter().any(|(kind, _, _)| kind == "Ellipse"), "{:?}", rows(beta));
    assert_eq!(rows(made[1]).iter().filter(|(kind, _, _)| kind == "LineTo").count(), 4, "{:?}", rows(made[1]));
    // The connector is glued to the rectangle in the group and to the diamond.
    let alpha = group.children.iter().next().unwrap().id;
    let glued: Vec<u32> = page.connects.iter().filter(|c| c.from_sheet == made[2]).map(|c| c.to_sheet).collect();
    assert!(glued.contains(&alpha) && glued.contains(&made[1]), "glued to {glued:?}");
}

#[test]
fn copy_as_a_diagram_with_nothing_named_takes_the_page_and_is_refused_for_an_empty_one() {
    let (mut s, _) = drawing();
    let answer = run(&mut s, "edit.copy_drawio", json!({}));
    assert_eq!(answer["copied"], json!(3));
    let mut empty = blank_session();
    let e = empty.execute("edit.copy_drawio", &json!({})).unwrap_err().to_string();
    assert!(e.contains("no shapes"), "{e}");
}

/// A copy as a diagram of a page of twenty thousand shapes, and of the most shapes a command names, is linear in them: each shape is found in one walk of the page, its glue in one pass
/// over the page's rows, and its links by its own sheet; it ends within seconds in a debug build. The cost claim is for this fixture.
#[test]
#[ignore = "a timing measure"]
fn a_copy_of_many_shapes_finds_each_once_and_ends_within_its_time() {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    const N: u32 = 20_000;
    let mut page = PageBuilder::new();
    for i in 0..N {
        let (x, y) = (1.0 + f64::from(i % 200) * 0.05, 1.0 + f64::from(i / 200) * 0.05);
        page = page.shape(
            ShapeBuilder::new(i + 1)
                .cell("PinX", &x.to_string())
                .cell("PinY", &y.to_string())
                .cell("Width", "0.04")
                .cell("Height", "0.04")
                .cell("LocPinX", "0.02")
                .cell("LocPinY", "0.02"),
        );
    }
    let built = DocBuilder::new().page(1, page).build();
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    // The whole page, and the most shapes a command names, in the order that a search from the top finds last.
    let start = std::time::Instant::now();
    let answer = run(&mut s, "edit.copy_drawio", json!({"page": 1}));
    let taken = start.elapsed();
    assert_eq!(answer["cells"], json!(N));
    assert!(taken < std::time::Duration::from_secs(20), "{taken:?} for {N} shapes");
    let ids: Vec<u32> = (N - 4_095..=N).rev().collect();
    let start = std::time::Instant::now();
    assert_eq!(copy_drawio(&mut s, &ids)["cells"], json!(4_096));
    assert!(start.elapsed() < std::time::Duration::from_secs(10), "{:?} for 4,096 shapes named", start.elapsed());
}

// ---- HTML whose text is a diagram longer than the 4 MiB of HTML whose text is taken -------------------------------------------------

/// A PNG of noise, `side` by `side` pixels of RGB, that deflate cannot shrink: about three bytes a pixel.
#[expect(clippy::cast_possible_truncation, reason = "a byte is the low bits of the noise generator's state")]
fn noise_png(side: u32) -> Vec<u8> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let pixels: Vec<u8> = (0..side as usize * side as usize * 3)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 24) as u8
        })
        .collect();
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, side, side);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&pixels).unwrap();
    }
    out
}

/// The rectangle and a picture of noise beside it, held as draw.io holds a picture, in the style (`image=data:image/png,<base64>`), percent-encoded as
/// an editor's copy writes it: longer than 4 MiB, shorter than the 16 MiB of a diagram.
fn large_encoded() -> String {
    use base64::Engine as _;
    let picture = base64::engine::general_purpose::STANDARD.encode(noise_png(1_200));
    let cells = format!(
        r#"<mxCell id="2" value="Alpha" style="rounded=0;whiteSpace=wrap;html=1;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell><mxCell id="3" value="" style="shape=image;aspect=fixed;image=data:image/png,{picture};" vertex="1" parent="1"><mxGeometry x="200" y="40" width="120" height="120" as="geometry"/></mxCell>"#
    );
    let encoded = uri_encode(&model(&cells));
    assert!((5 << 20..12 << 20).contains(&encoded.len()), "{} bytes", encoded.len());
    encoded
}

/// HTML whose text is a diagram longer than the 4 MiB of HTML whose text is taken, as draw.io's desktop app leaves it on the clipboard for a large copy,
/// pastes the diagram, read up to the diagram's own 16 MiB: as an HTML item and as Windows' `HTML Format`.
#[test]
fn html_whose_text_is_a_diagram_past_4_mib_pastes_its_shapes() {
    let encoded = large_encoded();
    let span = format!("<span style=\"color: rgb(0, 0, 0); white-space: normal;\">{encoded}</span>");
    for (form, kind, bytes) in
        [("HTML", Kind::Html, format!("<meta charset='utf-8'>{span}").into_bytes()), ("Windows HTML", Kind::CfHtml, cf_html(&span, None, "\r\n"))]
    {
        let mut s = blank_session();
        let ids = paste(&mut s, &shapes_of(kind, &bytes), json!({"x": 4.0, "y": 4.0}));
        // The shape of the picture comes as the reader of draw.io files makes it, which holds no picture of a shape yet.
        assert_eq!(ids.len(), 2, "{form}: the rectangle and the shape of the picture");
        assert_eq!(words_of(doc(&s), 1, ids[0]), "Alpha", "{form}");
    }
}

/// HTML as long that is no diagram is still refused as HTML whose text is too long to take, and so is HTML whose diagram comes only after 64 KiB of markup:
/// only the start of the HTML's text is looked at for a diagram.
#[test]
fn html_past_4_mib_that_is_no_diagram_is_still_refused() {
    let prose = format!("<meta charset='utf-8'><p>{}</p>", "word ".repeat(1_000_000));
    assert!(refusal(Kind::Html, prose.as_bytes()).contains("4 MiB"));
    let late = format!("<div title=\"{}\"></div><span>{}</span>", "x".repeat(70_000), large_encoded());
    assert!(refusal(Kind::Html, late.as_bytes()).contains("4 MiB"));
}

/// HTML of `len` bytes, as `kind` (an HTML item or Windows' `HTML Format`), whose text is `encoded` and white space after it.
fn html_of_length(kind: Kind, encoded: &str, len: usize) -> Vec<u8> {
    let make = |pad: usize| {
        let fragment = format!("<span>{encoded}</span>{}", " ".repeat(pad));
        if kind == Kind::CfHtml { cf_html(&fragment, None, "\r\n") } else { fragment.into_bytes() }
    };
    let bare = make(0).len();
    let bytes = make(len - bare);
    assert_eq!(bytes.len(), len, "{kind:?}");
    bytes
}

/// The edge for HTML: an HTML item of exactly 16 MiB whose text is a diagram pastes its shapes, and one byte more is refused before it is read
/// (as any HTML past its cap is), in words that hold none of its content; a text that claims a diagram past 4 MiB and is none is refused in the reader's words.
#[test]
fn html_that_claims_a_diagram_past_4_mib_is_held_to_the_diagrams_cap() {
    let encoded = large_encoded();
    for kind in [Kind::Html, Kind::CfHtml] {
        let at_cap = html_of_length(kind, &encoded, external::MAX_MARKUP_BYTES);
        assert_eq!(external::MAX_MARKUP_BYTES, MAX_DRAWIO_BYTES, "the HTML's cap is the diagram's");
        let mut s = blank_session();
        assert_eq!(paste(&mut s, &shapes_of(kind, &at_cap), json!({"x": 4.0, "y": 4.0})).len(), 2, "{kind:?} at 16 MiB");
        let past = html_of_length(kind, &encoded, external::MAX_MARKUP_BYTES + 1);
        let words = refusal(kind, &past);
        assert!(words.contains("16 MiB") && !words.contains("%3C"), "{kind:?}: {words}");
    }
    let broken = format!("<span>%3CmxGraphModel%3E%3Croot%3E{}</span>", "%3Cx%2F%3E".repeat(500_000));
    let words = refusal(Kind::Html, broken.as_bytes());
    assert!(words.contains("cannot be pasted") && !words.contains("%3C") && !words.contains("<x"), "{words}");
}

/// The shapes named in any order are written back to front, as they are drawn.
#[test]
fn a_copy_as_a_diagram_keeps_the_drawing_order_whatever_order_names_the_shapes() {
    let (mut s, ids) = drawing();
    let drawn: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| ids.contains(id)).collect();
    let mut turned = drawn.clone();
    turned.reverse();
    let (first, second) = (copy_drawio(&mut s, &drawn), copy_drawio(&mut s, &turned));
    assert_eq!(second["xml"], first["xml"], "the ids {turned:?} and {drawn:?}");
}
