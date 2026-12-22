//! **A text that says no size is drawn at DiaCraft's size by another program, and a text of another program that says no alignment is read as
//! that program draws it.** Through the engine: a drawing built by commands is saved as an `.odg` and read again, and a file built by hand, as LibreOffice writes one that leaves the alignment out, is opened.
//! The size a text states is written as it was; the size a text does not state is said once, in one style shared by every such text of the file, which the reader holds and makes no cell of.

use diacraft_doc::{CellAddr, Document, Lookup, RowKey, Shape};
use serde_json::json;

use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_drawing, rect};
use crate::{blank_session, run};

/// The shape `id` of the first page.
fn shape_of(d: &Document, id: u32) -> &Shape {
    d.pages.get(0).and_then(|p| p.shapes.iter().find(|s| s.id == id)).expect("the shape")
}

fn has_character_row(shape: &Shape) -> bool {
    shape.sheet.sections.iter().any(|s| s.name.as_str() == "Character" && !s.rows.is_empty())
}

/// The root's alignment.
fn root_alignment(d: &Document) -> Option<f64> {
    match d.style(0)?.sheet.lookup(&CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")) {
        Lookup::Found(cell) => cell.value.as_ref()?.number(),
        _ => None,
    }
}

/// The `draw:custom-shape` elements of `content`, in order.
fn shapes_of(content: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = content;
    while let Some(at) = rest.find("<draw:custom-shape") {
        let tail = &rest[at..];
        let end = tail.find("</draw:custom-shape>").map_or(tail.len(), |e| e + "</draw:custom-shape>".len());
        out.push(&tail[..end]);
        rest = &tail[end..];
    }
    out
}

/// A drawing of two rectangles, the first with plain words, the second with a size of its own (20 points), the third with words aligned left by a paragraph row.
fn three_texts() -> (diacraft_engine::Session, [u32; 3]) {
    let mut s = blank_session();
    let mut draw = |points: [[f64; 2]; 2], words: &str| {
        let made = run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": points}));
        let id = u32::try_from(made["id"].as_u64().expect("an id")).expect("a small id");
        run(&mut s, "shape.set_text", json!({"id": id, "page": 1, "text": words}));
        id
    };
    let plain = draw([[1.0, 9.0], [4.0, 10.5]], "Plain words");
    let sized = draw([[5.0, 9.0], [8.0, 10.5]], "Sized words");
    let aligned = draw([[1.0, 6.0], [4.0, 7.5]], "Aligned words");
    run(&mut s, "text.format", json!({"ids": [sized], "page": 1, "size": 20}));
    run(&mut s, "text.format", json!({"ids": [aligned], "page": 1, "align": "left"}));
    (s, [plain, sized, aligned])
}

#[test]
fn a_new_odg_says_the_size_of_a_text_that_states_none_once_and_reads_back_with_no_row_of_it() {
    let dir = Dir::new();
    let (mut s, [plain, sized, aligned]) = three_texts();
    let path = dir.path("sizes.odg");
    let said = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(said["checked"]["classes"], json!([]), "the file reads back as the drawing is: {said}");
    let content = content_of(&dir.read("sizes.odg"));
    // One style says the root's size, marked as no row's, and the plain and the aligned texts name it; the sized text keeps its own.
    assert_eq!(content.matches("diacraft:default-size=\"true\"").count(), 1, "one shared style: {content}");
    assert!(content.contains("fo:font-size=\"12pt\""), "the root's size, 12 points: {content}");
    assert!(content.contains("fo:font-size=\"20pt\""), "the text that states its size keeps it: {content}");
    let shapes = shapes_of(&content);
    let with_default = |words: &str| {
        let shape = shapes.iter().find(|e| e.contains(words)).unwrap_or_else(|| panic!("no shape of {words}"));
        shape.matches("<text:span ").count()
    };
    assert_eq!(with_default("Plain words"), 1, "{content}");
    assert_eq!(with_default("Aligned words"), 1, "{content}");
    assert_eq!(with_default("Sized words"), 1, "the one span its own row makes: {content}");
    // Read again: the words and the rows are the session's; the plain and the aligned texts hold no row of the size.
    let mut back = diacraft_engine::Session::new();
    run(&mut back, "file.open", json!({ "path": path }));
    let (had, now) = (crate::draw::shapes::edit::doc(&s), crate::draw::shapes::edit::doc(&back));
    for id in [plain, aligned] {
        assert_eq!(has_character_row(shape_of(now, id)), has_character_row(shape_of(had, id)), "shape {id}: the size is no row's");
    }
    assert!(has_character_row(shape_of(now, sized)), "a size a text states is a row");
    // A save of what was read is no edit.
    let again = run(&mut back, "file.save", json!({}));
    assert_eq!(again["edited"], json!(false), "{again}");
}

#[test]
fn a_text_of_another_program_that_says_no_alignment_is_read_as_that_program_draws_it_left() {
    let dir = Dir::new();
    let drawing = Drawing::new().page(&rect("Words", (2.0, 3.0, 4.0, 2.0), "Hello"));
    let s = open_drawing(&dir, &drawing);
    let d = crate::draw::shapes::edit::doc(&s);
    assert_eq!(root_alignment(d), Some(0.0), "no alignment said by the file: left");
    let id = id_of(d, 0, "Words");
    assert!(!has_character_row(shape_of(d, id)), "the text states no size, and none is made up");
}

#[test]
fn a_file_that_says_its_alignment_on_the_default_graphic_style_reads_as_it_says() {
    let dir = Dir::new();
    let styles = "<style:default-style style:family=\"graphic\"><style:paragraph-properties fo:text-align=\"center\"/></style:default-style>";
    let drawing = Drawing::new().common(styles).page(&rect("Words", (2.0, 3.0, 4.0, 2.0), "Hello"));
    let s = open_drawing(&dir, &drawing);
    assert_eq!(root_alignment(crate::draw::shapes::edit::doc(&s)), Some(1.0));
}

#[test]
fn a_new_package_reads_back_with_the_alignment_its_root_had() {
    let dir = Dir::new();
    let mut s = blank_session();
    let path = dir.path("root.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = diacraft_engine::Session::new();
    run(&mut back, "file.open", json!({ "path": path }));
    assert_eq!(root_alignment(crate::draw::shapes::edit::doc(&s)), Some(1.0));
    assert_eq!(root_alignment(crate::draw::shapes::edit::doc(&back)), Some(1.0), "the file DiaCraft wrote says it, and reads back as written");
}

/// A text edited in a file that says its size keeps it said: the new words are in the span of the shared style, and the save says nothing.
#[test]
fn a_text_edited_in_a_file_that_says_its_size_keeps_it_said() {
    let dir = Dir::new();
    let (mut s, _) = three_texts();
    let path = dir.path("edit.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut t = diacraft_engine::Session::new();
    run(&mut t, "file.open", json!({ "path": path }));
    // The shape of the first plain words, found by them (the reader numbers the shapes by place).
    let id = {
        let d = crate::draw::shapes::edit::doc(&t);
        let at = d.pages.get(0).and_then(|p| p.shapes.iter().position(|sh| shape_words(sh) == "Plain words")).expect("the shape is read back");
        d.pages.get(0).and_then(|p| p.shapes.get(at)).map(|sh| sh.id).expect("its id")
    };
    run(&mut t, "shape.set_text", json!({ "id": id, "page": 1, "text": "Other words" }));
    let said = run(&mut t, "file.save", json!({}));
    assert_eq!(said["edited"], json!(true), "{said}");
    assert_eq!(said["warnings"], json!([]), "{said}");
    let content = content_of(&dir.read("edit.odg"));
    let shapes = shapes_of(&content);
    let edited = shapes.iter().find(|e| e.contains("Other words")).unwrap_or_else(|| panic!("the new words are in the file: {content}"));
    assert!(edited.contains("<text:span "), "the words are in a span: {edited}");
    assert!(!edited.contains("Plain words"), "{edited}");
    // And the span's style is the one that says the size.
    let name = edited.split("text:style-name=\"").nth(1).and_then(|r| r.split('"').next()).expect("a style name");
    let from = content.find(&format!("style:name=\"{name}\"")).expect("the style");
    assert!(
        content[from..].starts_with(&format!("style:name=\"{name}\"")) && content[from..from + 400].contains("diacraft:default-size"),
        "{name}: {content}"
    );
}

/// The characters of a shape's text, as the model holds them.
fn shape_words(shape: &Shape) -> String {
    shape
        .text
        .as_ref()
        .map(|t| t.parts.iter().filter_map(|p| if let diacraft_doc::TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect::<String>())
        .unwrap_or_default()
}
