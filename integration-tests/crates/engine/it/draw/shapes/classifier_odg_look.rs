//! **A UML classifier saved as `.odg` looks in other programs as it does in DiaCraft.** In headless LibreOffice 26.8.3.1: a Class and an Interface joined by an
//! association drew as boxes, but the connector went off the page to the left, and the keyword `«Stereotype»` stood over the Class's name. Three causes, each measured by taking the markup apart:
//!
//! * the keyword line and the template parameter box hold `HideText` (a Class shows no stereotype and no template parameter), yet their words were written as plain characters, so a program that draws the
//!   markup drew them, and the parameter box, 0 by 0 and holding words, made LibreOffice route every connector glued to the group round a rectangle metres wide;
//! * the classifier's connection rows are the middles of the left, right, bottom and top sides (rows 0 to 3), where the fixed map is for the order of DiaCraft's basic shapes (top, left,
//!   bottom, right), so LibreOffice glued the ends to other sides than the ones DiaCraft draws them on; the group's entry in DiaCraft's document file now says the id of each row's side.
//!
//! The words and the glue read back as the session had them, and the save says nothing of either. No file of another program is used: the drawing is built by commands, and its markup is read here
//! by its elements.

use diacraft_container::xml::El;
use diacraft_doc::{Document, Shape, TextPart};
use serde_json::{Value as Json, json};

use crate::io::check::save_check_misses::{all, parse};
use crate::support::odg_build::{Dir, content_of, part_of};
use crate::{blank_session, run};

/// The classifiers dropped: a Class at (4, 6) and an Interface at (8, 3), as `(id, id)` of the two groups.
fn two_classifiers(s: &mut diacraft_engine::Session) -> (u32, u32) {
    let mut drop = |master: &str, x: f64, y: f64| {
        let made = run(s, "shape.drop", json!({"master": master, "stencil": "uml-class", "page": 1, "x": x, "y": y}));
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    (drop("uml-class.class", 4.0, 6.0), drop("uml-class.interface", 8.0, 3.0))
}

fn reopened(path: &str) -> diacraft_engine::Session {
    let mut s = diacraft_engine::Session::new();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The characters of an element and of every element in it (a `text:span` holds the characters of a run).
fn deep_text(el: &El) -> String {
    let mut out = el.text();
    for kid in el.elements() {
        out.push_str(&deep_text(kid));
    }
    out
}

/// The `draw:custom-shape` elements of a package's `content.xml`, each with the characters of its paragraphs and its width in millimetres (`None` when it says none).
fn shapes_in_markup(bytes: &[u8]) -> Vec<(String, Option<f64>)> {
    let root = parse(&content_of(bytes));
    let mut list = Vec::new();
    all(&root, &mut list);
    list.iter()
        .filter(|el| el.name == "draw:custom-shape")
        .map(|el: &&El| {
            let mut words = String::new();
            for paragraph in el.elements().filter(|k| k.name == "text:p") {
                words.push_str(&deep_text(paragraph));
            }
            let width = el.attr("svg:width").and_then(|w| w.strip_suffix("mm")).and_then(|w| w.parse::<f64>().ok());
            (words, width)
        })
        .collect()
}

/// Every text of the page's shapes, at every depth, as plain characters.
fn texts(d: &Document) -> Vec<String> {
    fn walk(shape: &Shape, out: &mut Vec<String>) {
        if let Some(text) = &shape.text {
            let mut chars = String::new();
            for part in &text.parts {
                if let TextPart::Chars(c) = part {
                    chars.push_str(c);
                }
            }
            out.push(chars);
        }
        for member in &shape.children {
            walk(member, out);
        }
    }
    let mut out = Vec::new();
    for shape in &d.pages.get(0).expect("a page").shapes {
        walk(shape, &mut out);
    }
    out
}

/// What each end of each connector on page 1 is glued to: `(shape, part)`.
fn glue_of(d: &Document) -> Vec<(u32, Option<u32>)> {
    let page = d.pages.get(0).expect("a page");
    let mut out: Vec<_> = page.connects.iter().map(|c| (c.to_sheet, c.to_part)).collect();
    out.sort();
    out
}

/// The glue ids of the connectors of the markup: `(draw:start-glue-point, draw:end-glue-point)` of each, in document order.
fn glue_ids(bytes: &[u8]) -> Vec<(Option<String>, Option<String>)> {
    let root = parse(&content_of(bytes));
    let mut list = Vec::new();
    all(&root, &mut list);
    list.iter()
        .filter(|el| el.name == "draw:connector")
        .map(|el| (el.attr("draw:start-glue-point").map(str::to_owned), el.attr("draw:end-glue-point").map(str::to_owned)))
        .collect()
}

fn saved(s: &mut diacraft_engine::Session, dir: &Dir, name: &str) -> (String, Json) {
    let path = dir.path(name);
    let said = run(s, "file.save_as", json!({ "path": path }));
    (path, said)
}

/// A hidden text is no characters of the markup: a Class shows no keyword and no template parameter, and an Interface shows its keyword. **No custom shape that the markup gives next to no width holds
/// characters** (LibreOffice routes a connector round a group that holds one as if the group were metres wide).
#[test]
fn a_class_saved_as_an_odg_holds_no_hidden_text_and_an_interface_holds_its_keyword() {
    let mut s = blank_session();
    two_classifiers(&mut s);
    let dir = Dir::new();
    let (path, said) = saved(&mut s, &dir, "look.odg");
    assert_eq!(said["checked"]["classes"], json!([]), "the file reads back as the drawing is: {said}");
    let shapes = shapes_in_markup(&dir.read("look.odg"));
    let words: Vec<&str> = shapes.iter().map(|(w, _)| w.as_str()).collect();
    assert!(!words.contains(&"\u{ab}Stereotype\u{bb}"), "the Class shows no stereotype, so the markup holds none: {words:?}");
    assert!(!words.contains(&"parameter"), "neither classifier shows its template parameter: {words:?}");
    assert!(words.contains(&"\u{ab}Interface\u{bb}"), "the Interface shows its keyword: {words:?}");
    for (words, width) in &shapes {
        if width.is_some_and(|w| w < 3.0) {
            assert!(words.is_empty(), "a shape of next to no width holds {words:?}");
        }
    }
    // The hidden words are DiaCraft's data and come back with the shapes that hold them.
    let back = reopened(&path);
    let all_texts = texts(crate::draw::shapes::edit::doc(&back));
    for expected in ["\u{ab}Stereotype\u{bb}", "parameter", "\u{ab}Interface\u{bb}", "ClassName", "InterfaceName"] {
        assert!(all_texts.iter().any(|t| t == expected), "the words {expected:?} come back: {all_texts:?}");
    }
}

/// The glue ids of an association between two classifiers are the sides the rows are on: the classifier's rows 0 to 3 are the middles of its left, right, bottom and top, and LibreOffice numbers
/// the sides 0 top, 1 right, 2 bottom, 3 left. The glue reads back as the session had it, and a second save is no edit.
#[test]
fn an_association_between_classifiers_names_the_sides_their_connection_points_are_on() {
    // The side of each row of a classifier, as the ids LibreOffice numbers.
    const SIDE_OF_ROW: [&str; 4] = ["3", "1", "2", "0"];
    for (from_row, to_row) in [(1u32, 0u32), (0, 1), (2, 3), (3, 2)] {
        let what = format!("rows {from_row} and {to_row}");
        let mut s = blank_session();
        let (class, interface) = two_classifiers(&mut s);
        let made =
            run(&mut s, "connector.add", json!({"page": 1, "from": {"id": class, "point": from_row}, "to": {"id": interface, "point": to_row}}));
        assert_eq!(made["begin"]["point"], json!(from_row), "{what}: {made}");
        assert_eq!(made["end"]["point"], json!(to_row), "{what}: {made}");
        let had = glue_of(crate::draw::shapes::edit::doc(&s));
        let dir = Dir::new();
        let (path, said) = saved(&mut s, &dir, "glued.odg");
        assert_eq!(said["checked"]["classes"], json!([]), "{what}: the file reads back as the drawing is: {said}");
        assert_eq!(said["warnings"], json!([]), "{what}: {said}");
        let ids = glue_ids(&dir.read("glued.odg"));
        assert_eq!(
            ids,
            vec![(Some(SIDE_OF_ROW[from_row as usize].to_owned()), Some(SIDE_OF_ROW[to_row as usize].to_owned()))],
            "{what}: the ends name the sides their rows are on"
        );
        let entries = part_of(&dir.read("glued.odg"), "DiaCraft/document.xml");
        assert!(entries.contains(r#"sides="3 1 2 0""#), "{what}: the group's entry says the id of each row's side: {entries}");
        let back = reopened(&path);
        assert_eq!(glue_of(crate::draw::shapes::edit::doc(&back)), had, "{what}: the glue reads back as it was");
        // A second save of what was read is no edit.
        let mut again = reopened(&path);
        let second = run(&mut again, "file.save", json!({}));
        assert_eq!(second["edited"], json!(false), "{what}: {second}");
    }
}
