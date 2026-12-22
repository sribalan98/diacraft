//! **A group that draws a figure of its own is written with one more member**: a custom shape on the group's frame whose path is the group's own
//! `Geometry`, first in the group when `DisplayMode` is 1 (the members over it), last otherwise, none when it is 0, on an automatic style of its own that carries `diacraft:face="1"`.
//! Another program draws it; DiaCraft folds it back into the group and makes no shape of it. **The group's entry in DiaCraft's document file still carries its
//! `Geometry`**, and a group that has an entry is read by it, as before; **a group with no entry** (a file another program saved without DiaCraft's document file) takes its frame, its outline
//! and its look from the member.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Text, TextPart, Value};

use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{custom, open, open_bytes, real};
use crate::write::shapes::write_groups::{group, member, num};
use crate::write::shapes::write_new::push_shape;

/// A `Geometry` section of one `MoveTo` and three `LineTo` rows drawing a triangle across a frame of `w` by `h` inches, its apex at `apex` of the height: the forms DiaCraft's own shapes
/// use (`Width`, `Width*0.5`, `Height*k`, 0), which a custom shape's path says.
fn triangle(w: f64, h: f64, apex: f64) -> Section {
    let mut geometry = Section::new("Geometry", Some(0));
    let apex_y = if apex == 1.0 { "Height".to_owned() } else { format!("Height*{apex}") };
    let points = [
        ("MoveTo", None, 0.0, None, 0.0),
        ("LineTo", Some("Width".to_owned()), w, None, 0.0),
        ("LineTo", Some("Width*0.5".to_owned()), w / 2.0, Some(apex_y), h * apex),
        ("LineTo", None, 0.0, None, 0.0),
    ];
    for (i, (kind, fx, x, fy, y)) in points.into_iter().enumerate() {
        let mut row = Row { row_type: Some(Arc::from(kind)), ix: Some(i as u32 + 1), ..Row::default() };
        row.cells.insert(CellName::new("X"), Cell::read(fx.as_deref(), Some(&x.to_string()), Some("IN"), None, &mut 1_000));
        row.cells.insert(CellName::new("Y"), Cell::read(fy.as_deref(), Some(&y.to_string()), Some("IN"), None, &mut 1_000));
        geometry.rows.push(Arc::new(row));
    }
    geometry
}

/// A group named `Faced` on the frame (10, 12) to (20, 19) centimetres, a margin round its two members (A 4 by 2, B 3 by 3), that draws a triangle across its frame, with the
/// `DisplayMode` given (none when `None`).
pub(crate) fn faced(first: u32, mode: Option<f64>) -> Shape {
    let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
    let mut g = group(first + 2, (10.0, 12.0, 20.0, 19.0), members);
    g.name = Some(Arc::from("Faced"));
    g.name_u = Some(Arc::from("Faced"));
    let sheet = Arc::make_mut(&mut g.sheet);
    sheet.sections.push(Arc::new(triangle(cm(10.0), cm(7.0), 1.0)));
    sheet.cells.insert(CellName::new("FillForegnd"), Cell::constant(Value::from_text("#ffcc00")));
    if let Some(mode) = mode {
        sheet.cells.insert(CellName::new("DisplayMode"), Cell::constant(Value::from_number(mode).unwrap()));
    }
    g
}

/// The `draw:g` of `content` and the shape elements it holds, each as its start tag's name.
fn members_of(content: &str) -> (String, Vec<String>) {
    let g = content.split("<draw:g").nth(1).unwrap().split("</draw:g>").next().unwrap().to_owned();
    let names = g
        .split('<')
        .skip(1)
        .filter_map(|t| t.split([' ', '>', '/']).next())
        .filter(|n| ["draw:custom-shape", "draw:rect"].contains(n))
        .map(str::to_owned)
        .collect();
    (g, names)
}

/// The automatic style named by the first `draw:custom-shape` of `g` in `content`.
fn style_of_first_custom(content: &str, g: &str) -> String {
    let tag = g.split("<draw:custom-shape").nth(1).unwrap();
    let name = tag.split("draw:style-name=\"").nth(1).unwrap().split('"').next().unwrap();
    content.split("<style:style ").find(|s| s.contains(&format!("style:name=\"{name}\""))).unwrap().split("</style:style>").next().unwrap().to_owned()
}

/// **The member is written first, last or not at all as `DisplayMode` says**, on the group's frame with a style that says `diacraft:face="1"` and the group's fill; the file reads back with the
/// group as the model has it (two members, its frame, its outline) and its own figure no shape of the model, noted as such in the index; a save of what was read is no edit.
#[test]
fn a_new_group_with_a_figure_of_its_own_is_written_with_one_more_member_as_its_display_mode_says() {
    for (what, mode, at) in [
        ("no DisplayMode (2)", None, Some(2)),
        ("DisplayMode 1", Some(1.0), Some(0)),
        ("DisplayMode 2", Some(2.0), Some(2)),
        ("DisplayMode 0", Some(0.0), None),
    ] {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let first = o.index.next_id(0).unwrap();
        push_shape(&mut o.doc, faced(first, mode));
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
        let content = crate::write::plan::write_core::part(&saved.bytes, "content.xml");
        let (g, names) = members_of(&content);
        assert_eq!(names.len(), if at.is_some() { 3 } else { 2 }, "{what}: {g}");
        if let Some(at) = at {
            assert_eq!(names[at], "draw:custom-shape", "{what}: the figure's place: {g}");
            let shapes: Vec<&str> = g.split("<draw:custom-shape").skip(1).map(|t| t.split("</draw:custom-shape>").next().unwrap()).collect();
            let figure = if at == 0 { shapes[0] } else { shapes[shapes.len() - 1] };
            for (name, want) in [("svg:width", "10cm"), ("svg:height", "7cm"), ("svg:x", "10cm")] {
                assert!(figure.contains(&format!("{name}=\"{want}\"")), "{what}: {name} {want}: {figure}");
            }
            assert!(figure.contains("draw:enhanced-path=\"M 0 21600 L 21600 21600 10800 0 0 21600 Z N\""), "{what}: the triangle: {figure}");
            let style = if at == 0 {
                style_of_first_custom(&content, &g)
            } else {
                style_of_first_custom(&content, &format!("<draw:custom-shape{}", g.rsplit("<draw:custom-shape").next().unwrap()))
            };
            assert!(style.contains(":face=\"1\"") && style.contains("draw:fill-color=\"#ffcc00\""), "{what}: {style}");
        }
        let back = open_bytes(saved.bytes.clone());
        let page = back.doc.pages.get(0).unwrap();
        assert_eq!(page.shapes.len(), 2, "{what}: no shape is made of the figure");
        let read = page.shapes.get(1).unwrap();
        assert_eq!(read.children.len(), 2, "{what}: two members");
        assert_eq!(read.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count(), 1, "{what}: the outline");
        for cell in ["PinX", "PinY", "Width", "Height"] {
            assert!((num(&back.doc, &[1], cell) - num(&o.doc, &[1], cell)).abs() < 1e-9, "{what}: {cell}");
        }
        assert_eq!(back.index.page(0).unwrap().faces().len(), usize::from(at.is_some()), "{what}: the index");
        assert_eq!(saved.index.page(0).unwrap().faces(), back.index.page(0).unwrap().faces(), "{what}: the save's index is the file's");
        let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
        assert!(!again.edited && again.bytes == saved.bytes, "{what}: what was read is saved as no edit");
    }
}

/// `bytes` with the package entries of DiaCraft's document file and its manifest row taken out: what LibreOffice's save leaves.
fn without_document_file(bytes: &[u8]) -> Vec<u8> {
    let package = diacraft_odg::package::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    let files: Vec<(String, Vec<u8>)> = package
        .parts()
        .filter(|n| !n.starts_with("DiaCraft/") && *n != "mimetype" && !n.starts_with("META-INF/"))
        .map(|n| (n.to_owned(), package.part(n).unwrap().to_vec()))
        .collect();
    crate::support::build::package(crate::support::build::DRAWING, files)
}

/// **A group with no entry takes its frame, its outline and its look from its figure**: the file a save wrote, with DiaCraft's document file taken out as another program's save takes it out,
/// reads back with the group on the figure's frame (wider than its members' box), the triangle, the figure's fill, two members and no shape of the figure. With the document file, the entry is
/// read and the figure is not (the same group, its outline from the entry).
#[test]
fn a_group_with_no_entry_takes_its_frame_outline_and_fill_from_its_figure() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, faced(first, None));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let alone = open_bytes(without_document_file(&saved.bytes));
    let page = alone.doc.pages.get(0).unwrap();
    assert_eq!(page.shapes.len(), 2, "no shape is made of the figure");
    let g = page.shapes.get(1).unwrap();
    assert_eq!(g.children.len(), 2);
    for (cell, want) in [("Width", cm(10.0)), ("Height", cm(7.0)), ("PinX", cm(15.0)), ("PinY", cm(15.5))] {
        assert!((num(&alone.doc, &[1], cell) - want).abs() < 1e-9, "{cell}: {} against {want}", num(&alone.doc, &[1], cell));
    }
    // The members are measured from the figure's corner: A's pin at (2, 1) cm in the group, as the model has it.
    assert!((num(&alone.doc, &[1, 0], "PinX") - cm(2.0)).abs() < 1e-9 && (num(&alone.doc, &[1, 0], "PinY") - cm(1.0)).abs() < 1e-9);
    let geometry = g.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").expect("the triangle");
    assert_eq!(geometry.rows.len(), 4);
    let fill = g.sheet.cell("FillForegnd").and_then(|c| c.value.as_ref()).map(|v| v.text().to_lowercase());
    assert_eq!(fill.as_deref(), Some("#ffcc00"), "the figure's fill");
    assert_eq!(alone.index.page(0).unwrap().faces().len(), 1);
    // With the document file the entry is read: the same frame and outline.
    let with = open_bytes(saved.bytes.clone());
    for cell in ["Width", "Height", "PinX", "PinY"] {
        assert!((num(&with.doc, &[1], cell) - num(&alone.doc, &[1], cell)).abs() < 1e-9, "{cell}");
    }
}

/// **A group of the file that gains a figure, changes it and loses it**: the file's `draw:g` of two rectangles is given a triangle (the save writes a member for it, last), the triangle is changed
/// (the member is written again in its place, with a new style, and the old style goes), and the group's `DisplayMode` is set to 0 (the member is taken out); each save reads back with the group
/// as the model has it and its figure noted or not in the index.
#[test]
fn a_group_of_the_file_gains_its_figure_has_it_written_again_and_loses_it() {
    let d = Drawing::a4().page(
        r#"<draw:g draw:name="G"><draw:rect svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"/><draw:rect svg:x="7cm" svg:y="6cm" svg:width="3cm" svg:height="3cm"/></draw:g>"#,
    );
    let o = open(&d);
    let (w, h) = (num(&o.doc, &[0], "Width"), num(&o.doc, &[0], "Height"));
    let edit = |doc: &Document, f: &dyn Fn(&mut diacraft_doc::Sheet)| {
        let mut doc = doc.clone();
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let g = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        f(Arc::make_mut(&mut g.sheet));
        doc
    };
    let figures = |bytes: &[u8]| crate::write::plan::write_core::part(bytes, "content.xml").matches(":face=\"1\"").count();
    let gained = edit(&o.doc, &|sheet| sheet.sections.push(Arc::new(triangle(w, h, 1.0))));
    let saved = real(&gained, &o.bytes, &o.index).unwrap_or_else(|e| panic!("gained: {e}"));
    let (_, names) = members_of(&crate::write::plan::write_core::part(&saved.bytes, "content.xml"));
    assert_eq!(names, ["draw:rect", "draw:rect", "draw:custom-shape"], "the figure last");
    assert_eq!(figures(&saved.bytes), 1);
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(back.doc.pages.get(0).unwrap().shapes.get(0).unwrap().children.len(), 2);
    assert_eq!(back.index.page(0).unwrap().faces().len(), 1);
    assert_eq!(saved.index.page(0).unwrap().faces(), back.index.page(0).unwrap().faces());
    // Changed: written again in its place.
    let changed = edit(&back.doc, &|sheet| {
        let at = sheet.sections.iter().position(|s| s.name.as_str() == "Geometry").unwrap();
        sheet.sections[at] = Arc::new(triangle(w, h, 0.5));
    });
    let resaved = real(&changed, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("changed: {e}"));
    let content = crate::write::plan::write_core::part(&resaved.bytes, "content.xml");
    assert!(content.contains("draw:enhanced-path=\"M 0 21600 L 21600 21600 10800 10800 0 21600 Z N\""), "the changed triangle: {content}");
    assert_eq!(figures(&resaved.bytes), 1, "one figure, and its old style gone: {content}");
    let again = open_bytes(resaved.bytes.clone());
    assert_eq!(again.index.page(0).unwrap().faces().len(), 1);
    // `DisplayMode` 0: taken out.
    let none = edit(&again.doc, &|sheet| {
        sheet.cells.insert(CellName::new("DisplayMode"), Cell::constant(Value::from_number(0.0).unwrap()));
    });
    let last = real(&none, &resaved.bytes, &again.index).unwrap_or_else(|e| panic!("none: {e}"));
    let (_, names) = members_of(&crate::write::plan::write_core::part(&last.bytes, "content.xml"));
    assert_eq!(names, ["draw:rect", "draw:rect"], "the figure taken out");
    assert_eq!(figures(&last.bytes), 0);
    let read = open_bytes(last.bytes.clone());
    assert!(read.index.page(0).unwrap().faces().is_empty());
    assert_eq!(read.doc.pages.get(0).unwrap().shapes.get(0).unwrap().children.len(), 2);
}

// ------------------------------------------------------------------------------------------------------------------ a group's own text

/// The characters a text shows: its characters and the shown form of its fields, in order.
fn words(shape: &Shape) -> String {
    shape
        .text
        .as_ref()
        .map(|t| {
            t.parts
                .iter()
                .filter_map(|p| match p {
                    TextPart::Chars(c) => Some(c.to_string()),
                    TextPart::Fld { text, .. } => Some(text.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The `Size` of each row of a sheet's `Character` section, by its `IX`.
fn sizes(shape: &Shape) -> Vec<(Option<u32>, Option<f64>)> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Character")
        .flat_map(|s| s.rows.iter().map(|r| (r.ix, r.cells.get("Size").and_then(|c| c.value.as_ref()?.number()))))
        .collect()
}

/// The pair of rectangles at 10 cm named `Worded`, whose own text is `parts`, formatted by two `Character` rows (12 and 18 points).
fn worded(first: u32, parts: Vec<TextPart>) -> Shape {
    let mut g = crate::write::shapes::write_groups::pair(first, 10.0, Some("Worded"));
    let sheet = Arc::make_mut(&mut g.sheet);
    let mut chars = Section::new("Character", None);
    for (ix, size) in [(0, "0.1666666666666667"), (1, "0.25")] {
        let mut row = Row { ix: Some(ix), ..Row::default() };
        row.cells.insert(CellName::new("Size"), Cell::read(None, Some(size), Some("PT"), None, &mut 1_000));
        chars.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(chars));
    g.text = Some(Arc::new(Text { parts, ..Text::default() }));
    g
}

/// A name in 12 points, a line break, then a title in 18 points (`Character` row 1).
fn name_and_title() -> Vec<TextPart> {
    vec![TextPart::Chars(Arc::from("Ann Lee\n")), TextPart::Cp(1), TextPart::Chars(Arc::from("Chief"))]
}

/// The custom shapes of `g` (a `draw:g`'s inside), each as its start tag and what it holds.
fn customs(g: &str) -> Vec<String> {
    g.split("<draw:custom-shape").skip(1).map(|t| t.split("</draw:custom-shape>").next().unwrap().to_owned()).collect()
}

/// The automatic style named `name` in `content`, from its start tag to its end.
fn style_named(content: &str, name: &str) -> String {
    content
        .split("<style:style ")
        .find(|s| s.contains(&format!("style:name=\"{name}\"")))
        .unwrap_or_else(|| panic!("no style {name}"))
        .split("</style:style>")
        .next()
        .unwrap()
        .to_owned()
}

/// The style a custom shape's start tag names.
fn style_of(custom: &str) -> String {
    custom.split("draw:style-name=\"").nth(1).unwrap().split('"').next().unwrap().to_owned()
}

/// Asserts the group `back` holds the words, the markers and the rows of `want`, and two members.
fn assert_worded(back: &Shape, want: &Shape, what: &str) {
    assert_eq!(back.children.len(), 2, "{what}: two members, and no shape of the face");
    assert_eq!(
        back.text.as_ref().map(|t| t.parts.clone()),
        want.text.as_ref().map(|t| t.parts.clone()),
        "{what}: the group's text, its marker included"
    );
    assert_eq!(sizes(back), sizes(want), "{what}: the rows of the text");
}

/// **A new group with text and no figure is written with a text face**: one more member, last, a custom shape on the group's frame with no fill and no line whose own
/// style says `diacraft:face="text"`, holding the group's words, which other programs draw. DiaCraft folds it back: the group holds its text with its marker and its rows, no shape is made of
/// the face, the index notes it, and a save of what was read is no edit. So by a save into a file and by the model writer.
#[test]
fn a_new_group_with_text_and_no_figure_is_written_with_a_text_face_and_reads_back_with_its_words() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, worded(first, name_and_title()));
    let want = o.doc.pages.get(0).unwrap().shapes.get(1).unwrap().clone();
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let model = diacraft_odg::write_with(&o.doc, None, &diacraft_odg::WriteOptions::default()).unwrap_or_else(|e| panic!("the model writer: {e}"));
    for (what, bytes) in [("a save into the file", &saved.bytes), ("the model writer", &model.bytes)] {
        let content = crate::write::plan::write_core::part(bytes, "content.xml");
        let (g, names) = members_of(&content);
        assert_eq!(names.len(), 3, "{what}: the two members and the face: {g}");
        let face = customs(&g).pop().unwrap();
        assert!(!face.contains("draw:name="), "{what}: the face last, with no name: {face}");
        for want in [">Ann Lee<", ">Chief<", "svg:width=\"8cm\"", "svg:height=\"6cm\"", "svg:x=\"10cm\""] {
            assert!(face.contains(want), "{what}: {want}: {face}");
        }
        let style = style_named(&content, &style_of(&face));
        for want in [":face=\"text\"", "draw:fill=\"none\"", "draw:stroke=\"none\""] {
            assert!(style.contains(want), "{what}: {want}: {style}");
        }
        assert!(!content.contains(":face=\"1\""), "{what}: no figure face: {content}");
        let back = open_bytes(bytes.clone());
        let page = back.doc.pages.get(0).unwrap();
        assert_eq!(page.shapes.len(), 2, "{what}: no shape of the face");
        assert_worded(page.shapes.get(1).unwrap(), &want, what);
        assert_eq!(back.index.page(0).unwrap().faces().len(), 1, "{what}: the index");
        let again = real(&back.doc, bytes, &back.index).unwrap_or_else(|e| panic!("{what}: saved again: {e}"));
        assert!(!again.edited && again.bytes == *bytes, "{what}: what was read is saved as no edit");
    }
}

/// **A group with a figure and text writes one face holding both** (`diacraft:face="1"`): the triangle and the words in one custom shape, first behind the members at `DisplayMode` 1;
/// the file reads back with the group's words and its outline, and one face.
#[test]
fn a_new_group_with_a_figure_and_text_writes_one_face_holding_both() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let mut g = faced(first, Some(1.0));
    g.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("Both"))], ..Text::default() }));
    push_shape(&mut o.doc, g);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let content = crate::write::plan::write_core::part(&saved.bytes, "content.xml");
    let (g, names) = members_of(&content);
    assert_eq!(names.len(), 3, "the two members and the face: {g}");
    let face = customs(&g).remove(0);
    assert!(!face.contains("draw:name="), "the face first, with no name: {face}");
    assert!(face.contains(">Both<") && face.contains("10800 0 0 21600 Z N"), "the words and the triangle in one face: {face}");
    assert_eq!((content.matches(":face=\"1\"").count(), content.matches(":face=\"text\"").count()), (1, 0), "{content}");
    let back = open_bytes(saved.bytes.clone());
    let read = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap();
    assert_eq!((read.children.len(), words(read).as_str()), (2, "Both"));
    assert_eq!(read.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count(), 1, "the outline");
    assert_eq!(back.index.page(0).unwrap().faces().len(), 1);
}

/// **A group of the file that gains a text, changes it and loses it** (a save into the file): the face is written anew (last), written again in its place, and taken out; each save reads back
/// with the group's words as the model has them and its face noted or not in the index.
#[test]
fn a_group_of_the_file_gains_its_text_has_it_written_again_and_loses_it() {
    let d = Drawing::a4().page(
        r#"<draw:g draw:name="G"><draw:rect svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"/><draw:rect svg:x="7cm" svg:y="6cm" svg:width="3cm" svg:height="3cm"/></draw:g>"#,
    );
    let o = open(&d);
    let with = |doc: &Document, words: Option<&str>| {
        let mut doc = doc.clone();
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let g = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        g.text = words.map(|w| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(w))], ..Text::default() }));
        doc
    };
    let faces = |bytes: &[u8]| crate::write::plan::write_core::part(bytes, "content.xml").matches(":face=\"text\"").count();
    let gained = with(&o.doc, Some("Hello"));
    let saved = real(&gained, &o.bytes, &o.index).unwrap_or_else(|e| panic!("gained: {e}"));
    let (g, names) = members_of(&crate::write::plan::write_core::part(&saved.bytes, "content.xml"));
    assert_eq!(names, ["draw:rect", "draw:rect", "draw:custom-shape"], "the face last: {g}");
    assert!(g.contains(">Hello<"), "{g}");
    assert_eq!(faces(&saved.bytes), 1);
    let back = open_bytes(saved.bytes.clone());
    let read = back.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!((read.children.len(), words(read).as_str()), (2, "Hello"));
    assert_eq!(back.index.page(0).unwrap().faces().len(), 1);
    // Changed: written again in its place, one face.
    let changed = with(&back.doc, Some("Hello again"));
    let resaved = real(&changed, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("changed: {e}"));
    let content = crate::write::plan::write_core::part(&resaved.bytes, "content.xml");
    assert!(content.contains(">Hello again<") && !content.contains(">Hello<"), "{content}");
    assert_eq!(faces(&resaved.bytes), 1, "{content}");
    let again = open_bytes(resaved.bytes.clone());
    assert_eq!(words(again.doc.pages.get(0).unwrap().shapes.get(0).unwrap()), "Hello again");
    // Lost: taken out.
    let lost = with(&again.doc, None);
    let last = real(&lost, &resaved.bytes, &again.index).unwrap_or_else(|e| panic!("lost: {e}"));
    let (_, names) = members_of(&crate::write::plan::write_core::part(&last.bytes, "content.xml"));
    assert_eq!(names, ["draw:rect", "draw:rect"], "the face taken out");
    assert_eq!(faces(&last.bytes), 0);
    let read = open_bytes(last.bytes.clone());
    assert!(read.index.page(0).unwrap().faces().is_empty());
    assert!(read.doc.pages.get(0).unwrap().shapes.get(0).unwrap().text.is_none(), "no text");
}

/// A package of `bytes` with `content.xml` given `edit`, every other entry as it was (the manifest and DiaCraft's document file among them): what another program that keeps DiaCraft's
/// file saves.
fn edited_content(bytes: &[u8], edit: impl Fn(&str) -> String) -> Vec<u8> {
    let package = diacraft_odg::package::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    let files: Vec<(String, Vec<u8>)> = package
        .parts()
        .filter(|n| *n != "mimetype")
        .map(|n| {
            let data = package.part(n).unwrap().to_vec();
            if n == "content.xml" { (n.to_owned(), edit(std::str::from_utf8(&data).unwrap()).into_bytes()) } else { (n.to_owned(), data) }
        })
        .collect();
    crate::support::build::write(Some(crate::support::build::DRAWING), &files)
}

/// **A face is folded into its group whether or not the group has an entry in DiaCraft's document file**: a file another program wrote, with a text face and a figure face and
/// no document file, gives each group the words; and a file DiaCraft wrote whose face's words another program changed (the document file kept) gives the group the changed words, the
/// markup winning over DiaCraft's data. No shape is made of a face.
#[test]
fn a_face_gives_its_group_the_words_with_or_without_an_entry() {
    let styles = concat!(
        r#"<style:style style:name="gr8" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="none" diacraft:face="text"/></style:style>"#,
        r##"<style:style style:name="gr9" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#ffcc00" diacraft:face="1"/></style:style>"##,
    );
    let face = |style: &str, words: &str| {
        format!(
            r#"<draw:custom-shape draw:style-name="{style}" svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="4cm"><text:p>{words}</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
        )
    };
    let page = format!(
        r#"<draw:g draw:name="T"><draw:rect svg:x="2cm" svg:y="2cm" svg:width="2cm" svg:height="1cm"/>{}</draw:g><draw:g draw:name="F">{}<draw:rect svg:x="2cm" svg:y="12cm" svg:width="2cm" svg:height="1cm"/></draw:g>"#,
        face("gr8", "Hello"),
        face("gr9", "World").replace("svg:y=\"1cm\"", "svg:y=\"11cm\""),
    );
    let o = open(&Drawing::a4().auto(styles).page(&page));
    let shapes = &o.doc.pages.get(0).unwrap().shapes;
    assert_eq!(shapes.len(), 2, "no shape of a face");
    let (t, f) = (shapes.get(0).unwrap(), shapes.get(1).unwrap());
    assert_eq!((t.children.len(), words(t).as_str()), (1, "Hello"), "the text face");
    assert!(!t.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry"), "a text face gives no outline");
    assert_eq!((f.children.len(), words(f).as_str()), (1, "World"), "the figure face");
    assert!(f.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry"), "a figure face gives its outline");
    for (g, x) in [(t, 4.0), (f, 4.0)] {
        assert!((g.sheet.cell("PinX").and_then(|c| c.value.as_ref()?.number()).unwrap() - cm(x)).abs() < 1e-9, "the group on the face's frame");
    }
    assert_eq!(o.index.page(0).unwrap().faces().len(), 2);
    // A file DiaCraft wrote, its words changed by another program that kept DiaCraft's document file.
    let mut w = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = w.index.next_id(0).unwrap();
    push_shape(&mut w.doc, worded(first, name_and_title()));
    let saved = real(&w.doc, &w.bytes, &w.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let changed = edited_content(&saved.bytes, |c| c.replace(">Ann Lee<", ">Bo Chen<"));
    let back = open_bytes(changed);
    let g = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap();
    assert_eq!(words(g), "Bo Chen\nChief", "the markup's words win");
    assert_eq!(g.children.len(), 2);
}

/// **A member's formula of its place is judged in the frame its value is measured in**: a group on its face's frame (a connector is glued to it) whose members another
/// program moved together, the face left where it was, reads each member's moved `PinX` as a value; a formula that agreed with the old place is left out.
#[test]
fn members_moved_without_their_face_drop_the_formula_that_no_longer_gives_their_place() {
    use crate::write::shapes::write_new::{connector, glue_part};
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let mut g = faced(first, None);
    let group_id = g.id;
    let width = cm(10.0);
    // A's pin is a fifth of the group's width from its left.
    let a = Arc::make_mut(g.children.get_mut(0).unwrap());
    Arc::make_mut(&mut a.sheet)
        .cells
        .insert(CellName::new("PinX"), Cell::with_formula(&format!("Sheet.{group_id}!Width*0.2"), Value::from_number(width * 0.2)));
    push_shape(&mut o.doc, g);
    let flow = first + 3;
    push_shape(&mut o.doc, connector(flow, (2.0, 22.0, 10.0, 15.0)));
    glue_part(&mut o.doc, flow, true, group_id, 3);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let pin = |doc: &Document| {
        let group = doc.pages.get(0).unwrap().shapes.get(1).unwrap();
        let a = group.children.get(0).unwrap();
        let cell = a.sheet.cell("PinX").unwrap();
        (cell.formula.text().map(str::to_owned), cell.value.as_ref().and_then(Value::number).unwrap())
    };
    let back = open_bytes(saved.bytes.clone());
    let unchanged = pin(&back.doc);
    assert!(unchanged.0.is_some(), "unmoved, the formula stays: {unchanged:?}");
    assert!((unchanged.1 - width * 0.2).abs() < 1e-6, "{unchanged:?}");
    // Both members 2.54 cm further right, the face where it was.
    let moved = edited_content(&saved.bytes, |c| {
        let mut out = c.to_owned();
        for name in ["A", "B"] {
            let at = out.find(&format!("draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no member {name}: {out}"));
            let start = at + out[at..].find("svg:x=\"").unwrap() + "svg:x=\"".len();
            let end = start + out[start..].find("cm\"").unwrap();
            let x: f64 = out[start..end].parse().unwrap();
            out.replace_range(start..end, &format!("{:.4}", x + 2.54));
        }
        out
    });
    // The group's entry keeps its frame, which moves with the members while their box is the size it was: the members are where they were in it, and the formula stays.
    let (formula, value) = pin(&open_bytes(moved.clone()).doc);
    assert!((value - width * 0.2).abs() < 1e-4, "the kept frame moved with the members: {value}");
    assert!(formula.is_some(), "so the formula still gives the place");
    // With no frame in the entry (another program that kept the styles and not the frame), the group is on its face's frame, which stayed where it was: the members moved, and the formula that
    // does not give that place is left out.
    let bare = crate::ext::carry::repack(&moved, "DiaCraft/document.xml", |text| {
        let mut out = text;
        for key in [" box=\"", " frame=\""] {
            while let Some(at) = out.find(key) {
                let end = at + key.len() + out[at + key.len()..].find('"').map_or(0, |e| e + 1);
                out.replace_range(at..end, "");
            }
        }
        out
    });
    let (formula, value) = pin(&open_bytes(bare).doc);
    assert!((value - (width * 0.2 + 1.0)).abs() < 1e-4, "the member is where the markup puts it: {value}");
    assert_eq!(formula, None, "a formula that does not give that place is left out");
}

/// **A group that holds only its face takes the face's place in the group round it, and not the page's origin beside it**: an inner group of a face at x 5 to 7 cm,
/// y 6 to 8 cm, with no member, makes the group round it 2 by 2 cm.
#[test]
fn a_group_of_only_a_face_has_the_faces_place_in_the_group_round_it() {
    let style = r#"<style:style style:name="gr8" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="none" diacraft:face="text"/></style:style>"#;
    let face = r#"<draw:custom-shape draw:style-name="gr8" svg:x="5cm" svg:y="6cm" svg:width="2cm" svg:height="2cm"><text:p>Face</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#;
    let page = format!(r#"<draw:g draw:name="Outer"><draw:g draw:name="Inner">{face}</draw:g></draw:g>"#);
    let o = open(&Drawing::a4().auto(style).page(&page));
    let outer = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    let inner = outer.children.get(0).unwrap();
    for (shape, name) in [(outer, "outer"), (inner, "inner")] {
        let at = |cell: &str| shape.sheet.cell(cell).and_then(|c| c.value.as_ref()?.number()).unwrap();
        assert!((at("Width") - cm(2.0)).abs() < 1e-9 && (at("Height") - cm(2.0)).abs() < 1e-9, "{name}: {} by {}", at("Width"), at("Height"));
    }
}

/// **A group with two faces folds the first and reads the second as a shape, with a warning** (one face a group at most).
#[test]
fn a_second_face_of_a_group_is_read_as_a_shape_with_a_warning() {
    let style = r#"<style:style style:name="gr8" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="none" diacraft:face="text"/></style:style>"#;
    let face = |words: &str| {
        format!(
            r#"<draw:custom-shape draw:style-name="gr8" svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="4cm"><text:p>{words}</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#
        )
    };
    let page = format!(
        r#"<draw:g draw:name="T"><draw:rect svg:x="2cm" svg:y="2cm" svg:width="2cm" svg:height="1cm"/>{}{}</draw:g>"#,
        face("One"),
        face("Two")
    );
    let (doc, report) = Drawing::a4().auto(style).page(&page).read();
    let g = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!(words(g), "One", "the first face is the group's words");
    assert_eq!(g.children.len(), 2, "the rectangle and the second face, read as a shape");
    assert_eq!(words(g.children.get(1).unwrap()), "Two");
    assert_eq!(report.warned("group_face_twice"), 1, "{:?}", report.warnings);
}

/// **A group whose entry keeps no frame takes its face's**: a group a connector is glued to has its frame, which is not the box of its members, kept in no entry
/// and was read back as that box; its face is written on its frame, so the file reads back with the group's frame as the model has it, the connector glued to it, and the
/// save says nothing of a frame not kept.
#[test]
fn a_glued_group_whose_entry_keeps_no_frame_reads_back_on_its_faces_frame() {
    use crate::write::shapes::write_new::{connector, glue_part};
    for words in [false, true] {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let first = o.index.next_id(0).unwrap();
        let mut g = faced(first, None);
        let group_id = g.id;
        if words {
            g.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("Framed"))], ..Text::default() }));
        }
        push_shape(&mut o.doc, g);
        let flow = first + 3;
        push_shape(&mut o.doc, connector(flow, (2.0, 22.0, 10.0, 15.0)));
        glue_part(&mut o.doc, flow, true, group_id, 3);
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("words {words}: not saved: {e}"));
        assert!(crate::write::shapes::write_groups::unkept(&saved.notes).is_empty(), "words {words}: {:?}", saved.notes);
        let back = open_bytes(saved.bytes.clone());
        for cell in ["PinX", "PinY", "Width", "Height"] {
            assert!((num(&back.doc, &[1], cell) - num(&o.doc, &[1], cell)).abs() < 1e-9, "words {words}: {cell}");
        }
        for cell in ["PinX", "PinY"] {
            assert!((num(&back.doc, &[1, 0], cell) - num(&o.doc, &[1, 0], cell)).abs() < 1e-9, "words {words}: the first member's {cell}");
        }
        let group = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().id;
        assert!(back.doc.pages.get(0).unwrap().connects.iter().any(|c| c.to_sheet == group), "words {words}: the connector glued to the group");
        let again = real(&back.doc, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("words {words}: saved again: {e}"));
        assert!(!again.edited, "words {words}: what was read is saved as no edit");
    }
}
