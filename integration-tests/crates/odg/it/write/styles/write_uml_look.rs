//! **What another program draws of a UML classifier is what DiaCraft draws** (item 5). Two rules of the writer, each seen first in headless
//! LibreOffice 26.8.3.1, where a Class and an Interface joined by an association drew as boxes with the connector routed off the page and the keyword `«Stereotype»` over the Class's name.
//!
//! * A shape whose text is hidden (`HideText`) is written with no characters, and its words come back from DiaCraft's data: a hidden keyword line is
//!   not drawn, and a hidden template parameter box, 0 by 0, holds no characters that would make LibreOffice take the group for a rectangle metres
//!   wide.
//! * A group whose first four connection rows are the four side middles in an order of its own (a classifier's: left, right, bottom, top) names the side each row is on, and its entry in the document
//!   file says the four, so that the file read again gives each id its row. A save into a file that numbers a group another way than the file did names the ends glued to it again.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Text, TextPart};
use diacraft_odg::{OriginalPackage, WriteOptions, write_with};

use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{Open, custom, move_by, open, open_bytes, part};
use crate::write::shapes::write_groups::{cell, group, member};
use crate::write::shapes::write_new::{connector, glue, push_shape, rectangle};

fn words(text: &str) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() })
}

/// The characters of the `text:p` paragraphs of the markup's `draw:custom-shape` elements, one string for each shape.
fn shape_words(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = content;
    while let Some(at) = rest.find("<draw:custom-shape") {
        let tail = &rest[at..];
        let end = tail.find("</draw:custom-shape>").map_or(tail.len(), |e| e + "</draw:custom-shape>".len());
        let element = &tail[..end];
        let mut chars = String::new();
        let mut inner = element;
        while let Some(p) = inner.find("<text:p") {
            let after = &inner[p..];
            let Some(open_end) = after.find('>') else { break };
            if after.as_bytes().get(open_end.saturating_sub(1)) == Some(&b'/') {
                inner = &after[open_end..];
                continue;
            }
            let body = &after[open_end + 1..];
            let close = body.find("</text:p>").unwrap_or(body.len());
            chars.push_str(&body[..close]);
            inner = &body[close..];
        }
        // The characters, with the tags of the spans taken out.
        let mut bare = String::new();
        let mut in_tag = false;
        for c in chars.chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => bare.push(c),
                _ => {}
            }
        }
        out.push(bare);
        rest = &tail[end..];
    }
    out
}

fn a_rectangle_with_words(id: u32, hidden: Option<f64>) -> Shape {
    let mut shape = rectangle(id, "Keyword", (3.0, 3.0, 6.0, 2.0));
    shape.text = Some(words("hidden words"));
    if let Some(hidden) = hidden {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("HideText"), cell(None, hidden));
    }
    shape
}

/// The text of the shape `id` of the first page.
fn text_of(doc: &Document, id: u32) -> String {
    let shape = doc.pages.get(0).and_then(|p| p.shapes.iter().find(|s| s.id == id)).expect("the shape");
    shape
        .text
        .as_ref()
        .map(|t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect::<String>())
        .unwrap_or_default()
}

fn saved(doc: &Document, options: &WriteOptions) -> Vec<u8> {
    write_with(doc, None, options).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

/// Whether the characters `spoken` hold `word` as a word.
fn holds_word(spoken: &[String], word: &str) -> bool {
    spoken.iter().any(|chars| chars.split_whitespace().any(|w| w == word))
}

/// A shape that holds a `HideText` cell of its own that is not 0 is written with no characters, and its words come back with the cell; a shape that holds `HideText` 0, or none, is written as it was.
#[test]
fn a_shape_with_hide_text_set_writes_no_characters_and_gets_its_words_back() {
    for (hidden, shown) in [(Some(1.0), false), (Some(0.0), true), (None, true)] {
        let what = format!("HideText {hidden:?}");
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let id = o.index.next_id(0).unwrap();
        push_shape(&mut o.doc, a_rectangle_with_words(id, hidden));
        let bytes = saved(&o.doc, &WriteOptions::default());
        let content = part(&bytes, "content.xml");
        let spoken: Vec<String> = shape_words(&content).into_iter().filter(|w| !w.is_empty()).collect();
        for word in ["hidden", "words"] {
            assert_eq!(holds_word(&spoken, word), shown, "{what}: the markup holds the word {word:?} only when the text is shown: {spoken:?}");
        }
        let back = open_bytes(bytes);
        assert_eq!(text_of(&back.doc, id), "hidden words", "{what}: the words are the shape's, hidden or not");
        let hide =
            back.doc.pages.get(0).and_then(|p| p.shapes.iter().find(|s| s.id == id)).and_then(|s| s.sheet.cell("HideText")?.value.as_ref()?.number());
        assert_eq!(hide, hidden, "{what}: the cell comes back as it was");
    }
}

/// A hidden text the caller names (a shape whose `HideText` is its master's) is written with no characters too.
#[test]
fn a_shape_the_caller_says_has_hidden_text_writes_no_characters() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, a_rectangle_with_words(id, None));
    let page = o.doc.pages.get(0).unwrap().id;
    let options = WriteOptions { hidden_text: Arc::new([(page, id)].into_iter().collect()), ..WriteOptions::default() };
    let bytes = saved(&o.doc, &options);
    let spoken = shape_words(&part(&bytes, "content.xml"));
    for word in ["hidden", "words"] {
        assert!(!holds_word(&spoken, word), "the markup holds the word {word:?} of a hidden text: {spoken:?}");
    }
    let back = open_bytes(bytes);
    assert_eq!(text_of(&back.doc, id), "hidden words");
}

/// A classifier's group: `Class` at (3, 12) to (11, 18) centimetres, its four rows the middles of its left, right, bottom and top sides.
fn classifier(first: u32, name: &str, x0: f64) -> Shape {
    let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
    let mut g = group(first + 2, (x0, 12.0, x0 + 8.0, 18.0), members);
    let (w, h) = (cm(8.0), cm(6.0));
    let sheet = Arc::make_mut(&mut g.sheet);
    let mut connection = Section::new("Connection", None);
    for (ix, (xf, x, yf, y)) in [
        (None, 0.0, Some("Height*0.5"), h / 2.0),
        (Some("Width"), w, Some("Height*0.5"), h / 2.0),
        (Some("Width*0.5"), w / 2.0, None, 0.0),
        (Some("Width*0.5"), w / 2.0, Some("Height"), h),
    ]
    .into_iter()
    .enumerate()
    {
        let mut row = Row { ix: Some(ix as u32), ..Row::default() };
        for (name, formula, value) in [("X", xf, x), ("Y", yf, y)] {
            row.cells.insert(CellName::new(name), cell(formula, value));
        }
        for (name, value) in [("DirX", 0.0), ("DirY", 0.0), ("Type", 0.0)] {
            row.cells.insert(CellName::new(name), Cell::read(None, Some(&value.to_string()), None, None, &mut 1_000));
        }
        connection.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(connection));
    g.name = Some(Arc::from(name));
    g.name_u = Some(Arc::from(name));
    g
}

/// The glue the page holds: `(connector's cell, the name of the shape it is glued to, the part)`.
fn glued(doc: &Document) -> Vec<(String, String, Option<u32>)> {
    let page = doc.pages.get(0).unwrap();
    let name_of = |id: u32| page.shapes.iter().find(|s| s.id == id).and_then(|s| s.name_u.as_deref().map(str::to_owned)).unwrap_or_default();
    let mut out: Vec<_> = page.connects.iter().map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), name_of(c.to_sheet), c.to_part)).collect();
    out.sort();
    out
}

/// The ids a connector end of the markup names: the `draw:start-glue-point` and the `draw:end-glue-point`.
fn named_ids(content: &str) -> (Option<String>, Option<String>) {
    let start = content.find("<draw:connector").expect("a connector");
    let tag = &content[start..start + content[start..].find('>').expect("a tag")];
    let attr = |name: &str| tag.find(&format!("{name}=\"")).map(|at| tag[at + name.len() + 2..].split('"').next().unwrap_or_default().to_owned());
    (attr("draw:start-glue-point"), attr("draw:end-glue-point"))
}

/// A connector glued to rows of a classifier names the side each row is on, and the entry in the document file says the four ids, so that the glue reads back as the model has it. A group the caller
/// gives no sides is numbered by the fixed map as before.
#[test]
fn a_connector_glued_to_a_classifier_names_the_side_of_the_row() {
    // Row 1 is the right side's middle (LibreOffice's 1); row 0 the left's (3); row 2 the bottom's (2); row 3 the top's (0).
    for (begin_row, end_row, ids) in [(1u32, 0u32, ("1", "3")), (0, 1, ("3", "1")), (2, 3, ("2", "0")), (3, 2, ("0", "2"))] {
        let what = format!("rows {begin_row} and {end_row}");
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let first = o.index.next_id(0).unwrap();
        let (class, interface) = (classifier(first, "Class", 3.0), classifier(first + 3, "Interface", 13.0));
        let (class_id, interface_id) = (class.id, interface.id);
        push_shape(&mut o.doc, class);
        push_shape(&mut o.doc, interface);
        let link = first + 6;
        push_shape(&mut o.doc, connector(link, (11.0, 15.0, 13.0, 15.0)));
        glue(&mut o.doc, link, true, class_id, begin_row);
        glue(&mut o.doc, link, false, interface_id, end_row);
        let page = o.doc.pages.get(0).unwrap().id;
        let sides: HashMap<(u32, u32), [u32; 4]> = [((page, class_id), [3, 1, 2, 0]), ((page, interface_id), [3, 1, 2, 0])].into_iter().collect();
        let options = WriteOptions { group_sides: Arc::new(sides), ..WriteOptions::default() };
        let bytes = saved(&o.doc, &options);
        let content = part(&bytes, "content.xml");
        assert_eq!(named_ids(&content), (Some(ids.0.to_owned()), Some(ids.1.to_owned())), "{what}: the ends name the sides their rows are on");
        let entries = part(&bytes, "DiaCraft/document.xml");
        assert_eq!(entries.matches(r#"sides="3 1 2 0""#).count(), 2, "{what}: each classifier's entry says the id of each row's side: {entries}");
        let back = open_bytes(bytes);
        assert_eq!(glued(&back.doc), glued(&o.doc), "{what}: the glue reads back as the model has it");
        // Without the sides, the fixed map numbers the rows as it always has.
        let plain = saved(&o.doc, &WriteOptions::default());
        let by_map = named_ids(&part(&plain, "content.xml"));
        let fixed = |row: u32| ["0", "3", "2", "1"][row as usize].to_owned();
        assert_eq!(by_map, (Some(fixed(begin_row)), Some(fixed(end_row))), "{what}: no sides, the fixed map");
    }
}

/// The sides a classifier's rows are on, said for every group of the first page.
fn sides_of_classifiers(doc: &Document) -> WriteOptions {
    let page = doc.pages.get(0).expect("a page");
    let sides: HashMap<(u32, u32), [u32; 4]> =
        page.shapes.iter().filter(|s| !s.children.is_empty()).map(|s| ((page.id, s.id), [3, 1, 2, 0])).collect();
    WriteOptions { group_sides: Arc::new(sides), ..WriteOptions::default() }
}

/// The save of `file`'s model into the file it was read from, with `options`.
fn spliced(file: &Open, options: &WriteOptions) -> Vec<u8> {
    write_with(&file.doc, Some(&OriginalPackage { bytes: &file.bytes, index: &file.index }), options)
        .unwrap_or_else(|e| panic!("not saved: {e}"))
        .bytes
}

/// The `ID` of the group of the first page named `name`.
fn id_named(doc: &Document, name: &str) -> u32 {
    doc.pages.get(0).and_then(|p| p.shapes.iter().find(|s| s.name_u.as_deref() == Some(name))).map(|s| s.id).expect("the group")
}

/// **A save into a file that numbers a group another way names the ends glued to it again.** The file's ends stand as the file numbered the group: by the sides its rows are on, when the entry says
/// them, else by the fixed map. A save that gives the group other sides (a group whose rows are another look's), or none, writes the ends glued to it by the new numbering, and the file read again
/// has each end on the row it had; before, the entry said the new numbering and the ends the old one, so each end read back on another row.
#[test]
fn a_save_into_a_file_names_the_ends_of_a_group_again_when_its_side_ids_change() {
    let fixed = |row: u32| ["0", "3", "2", "1"][row as usize].to_owned();
    let by_side = |row: u32| ["3", "1", "2", "0"][row as usize].to_owned();
    for (begin_row, end_row) in [(1u32, 0u32), (2, 3), (3, 1)] {
        let what = format!("rows {begin_row} and {end_row}");
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let first = o.index.next_id(0).unwrap();
        let (class, interface) = (classifier(first, "Class", 3.0), classifier(first + 3, "Interface", 13.0));
        let (class_id, interface_id) = (class.id, interface.id);
        push_shape(&mut o.doc, class);
        push_shape(&mut o.doc, interface);
        let link = first + 6;
        push_shape(&mut o.doc, connector(link, (11.0, 15.0, 13.0, 15.0)));
        glue(&mut o.doc, link, true, class_id, begin_row);
        glue(&mut o.doc, link, false, interface_id, end_row);
        let ids = |bytes: &[u8]| named_ids(&part(bytes, "content.xml"));
        let wanted = |name: &dyn Fn(u32) -> String| (Some(name(begin_row)), Some(name(end_row)));
        // The file a model save made, numbered by the sides.
        let made = saved(&o.doc, &sides_of_classifiers(&o.doc));
        assert_eq!(ids(&made), wanted(&by_side), "{what}: the first file names the sides");
        // A save into it that gives the groups no sides: the fixed map.
        let mut file = open_bytes(made);
        let class_now = id_named(&file.doc, "Class");
        move_by(&mut file.doc, 0, class_now, 0.5, 0.0);
        let plain = spliced(&file, &WriteOptions::default());
        assert_eq!(ids(&plain), wanted(&fixed), "{what}: a group with no sides is numbered by the fixed map again");
        assert!(!part(&plain, "DiaCraft/document.xml").contains("sides="), "{what}: and its entry says none");
        let back = open_bytes(plain);
        assert_eq!(glued(&back.doc), glued(&o.doc), "{what}: the glue reads back as the model has it");
        // And into that, the sides again.
        let mut file = back;
        let class_now = id_named(&file.doc, "Class");
        move_by(&mut file.doc, 0, class_now, 0.5, 0.0);
        let sided = spliced(&file, &sides_of_classifiers(&file.doc));
        assert_eq!(ids(&sided), wanted(&by_side), "{what}: the sides are named again");
        assert_eq!(part(&sided, "DiaCraft/document.xml").matches(r#"sides="3 1 2 0""#).count(), 2, "{what}: both entries say them");
        assert_eq!(glued(&open_bytes(sided).doc), glued(&o.doc), "{what}: the glue reads back as the model has it");
    }
}
