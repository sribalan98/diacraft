//! A drawing with a background page saved as `.odg`: every background page is a `style:master-page` of `styles.xml` that holds its
//! shapes, a page of another size names a copy made for its size, a background of a background is kept in DiaCraft's data, and the file reads back as the drawing was.
//!
//! **Every read-back goes through the real reader (`read`) and every file through the real writer (`write_with`).**

use std::sync::Arc;

use diacraft_container::zip::{ArchiveWriter, Method};
use diacraft_doc::{Cell, CellAddr, CellName, Document, Page, Row, Section, Shape, ShapeList, Value};
use diacraft_odg::package::Package;
use diacraft_odg::{Limits, WriteOptions, Written, read, write_with};

use crate::write::plan::write_core::{Open, num_of, open_bytes, part, real, set_num};
use crate::write::shapes::write_new::rectangle;

// ------------------------------------------------------------------------------------------------------------------------------ margins and orientation make no copy

const MARGINS: [&str; 4] = ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"];

// ------------------------------------------------------------------------------------------------------------------------------ the drawings

/// A rectangle `w` by `h` inches whose pin is `pin` (up from the bottom left of its page).
pub fn rect_in(id: u32, name: &str, pin: (f64, f64), (w, h): (f64, f64)) -> Shape {
    let mut shape = rectangle(id, name, (1.0, 1.0, 1.0, 1.0));
    for (cell, value) in [("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0), ("PinX", pin.0), ("PinY", pin.1)] {
        set_num(&mut shape, cell, value);
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Geometry") {
        for row in Arc::make_mut(section).rows.iter_mut() {
            let row = Arc::make_mut(row);
            for (name, full) in [("X", w), ("Y", h)] {
                if let Some(c) = row.cells.get_mut(name)
                    && c.formula.text().is_some()
                {
                    c.value = Value::from_number(full);
                }
            }
        }
    }
    shape
}

pub fn set_page_size(doc: &mut Document, at: usize, (w, h): (f64, f64)) {
    let page = Arc::make_mut(doc.pages.get_mut(at).expect("no such page"));
    let sheet = Arc::make_mut(&mut page.sheet);
    for (name, value) in [("PageWidth", w), ("PageHeight", h)] {
        let cell = sheet.cells.get_mut(name).unwrap_or_else(|| panic!("no cell {name}"));
        cell.value = Value::from_number(value);
        cell.unit = Some(Arc::from("IN"));
    }
}

pub fn page_mut(doc: &mut Document, at: usize) -> &mut Page {
    Arc::make_mut(doc.pages.get_mut(at).expect("no such page"))
}

/// A page of the sheet of the first page of `doc`, under `id` and `name`, holding `shapes`.
pub fn page_like_first(doc: &Document, id: u32, name: &str, shapes: Vec<Shape>) -> Page {
    let mut page = Page::new(id, name);
    page.sheet = Arc::clone(&doc.pages.get(0).expect("a page").sheet);
    page.shapes = ShapeList::new();
    for s in shapes {
        page.shapes.push(Arc::new(s));
    }
    page
}

/// A background page of `doc` (`id`, `name`), as large as its first page.
pub fn background(doc: &Document, id: u32, name: &str, shapes: Vec<Shape>) -> Page {
    let mut page = page_like_first(doc, id, name, shapes);
    page.background = true;
    page
}

/// The drawing: `Page-1`, 8.5 by 11 in, whose background is `Background-1`, of the same size, holding a rectangle 2 by 1 in with its pin at (2, 10).
pub fn v126() -> Document {
    let mut doc = Document::new_blank();
    set_page_size(&mut doc, 0, (8.5, 11.0));
    let back = background(&doc, 2, "Background-1", vec![rect_in(1, "Box", (2.0, 10.0), (2.0, 1.0))]);
    doc.pages.push(Arc::new(back));
    page_mut(&mut doc, 0).back_page = Some(2);
    doc
}

/// The drawing: V126 with a second foreground page `Page-2`, 11 by 8.5 in, that names `Background-1` too.
pub fn v127() -> Document {
    let mut doc = v126();
    let mut second = page_like_first(&doc, 3, "Page-2", Vec::new());
    second.back_page = Some(2);
    doc.pages.insert(1, Arc::new(second)).unwrap_or_else(|_| panic!("no room for a page"));
    set_page_size(&mut doc, 1, (11.0, 8.5));
    doc
}

/// An ellipse 3 by 2 in with its pin at (4, 4), as a rectangle whose outline is one `Ellipse` row.
pub fn oval(id: u32, name: &str) -> Shape {
    let mut shape = rect_in(id, name, (4.0, 4.0), (3.0, 2.0));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.retain(|s| s.name.as_str() != "Geometry");
    let mut row = Row { row_type: Some(Arc::from("Ellipse")), ix: Some(1), ..Row::default() };
    for (cell, formula, value) in [
        ("X", "Width*0.5", 1.5),
        ("Y", "Height*0.5", 1.0),
        ("A", "Width", 3.0),
        ("B", "Height*0.5", 1.0),
        ("C", "Width*0.5", 1.5),
        ("D", "Height", 2.0),
    ] {
        row.cells.insert(CellName::new(cell), Cell::read(Some(formula), Some(&value.to_string()), Some("IN"), None, &mut 1_000));
    }
    let mut geometry = Section::new("Geometry", Some(0));
    geometry.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(geometry));
    shape
}

/// The drawing: `Page-1` names the background page `B`, which names the background page `C`; `C` holds an ellipse and `B` a rectangle.
pub fn v128() -> Document {
    let mut doc = Document::new_blank();
    set_page_size(&mut doc, 0, (8.5, 11.0));
    let c = background(&doc, 3, "C", vec![oval(1, "Oval")]);
    let mut b = background(&doc, 2, "B", vec![rect_in(1, "Box", (2.0, 10.0), (2.0, 1.0))]);
    b.back_page = Some(3);
    doc.pages.push(Arc::new(b));
    doc.pages.push(Arc::new(c));
    page_mut(&mut doc, 0).back_page = Some(2);
    doc
}

// ------------------------------------------------------------------------------------------------------------------------------ helpers

pub fn written(doc: &Document) -> Written {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the writer refused: {e} ({})", e.class()))
}

pub fn read_back(bytes: &[u8]) -> Document {
    let (doc, report) = read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("the file does not read: {e}"));
    assert!(!report.warnings.iter().any(|w| w.to_string().contains("diacraft_")), "{:?}", report.warnings);
    doc
}

/// The page named `name`.
pub fn named<'a>(doc: &'a Document, name: &str) -> &'a Page {
    doc.pages.iter().find(|p| &*p.name == name).unwrap_or_else(|| panic!("no page {name} in {:?}", page_names(doc)))
}

pub fn page_names(doc: &Document) -> Vec<String> {
    doc.pages.iter().map(|p| p.name.to_string()).collect()
}

/// The name of the page `page`'s background page, if it has one.
pub fn back_name(doc: &Document, page: &str) -> Option<String> {
    let id = named(doc, page).back_page?;
    Some(doc.page(id).unwrap_or_else(|| panic!("{page} names no page")).name.to_string())
}

/// The `style:master-page` elements of `styles`, each to its end, as written.
pub fn masters(styles: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = styles;
    while let Some(at) = rest.find("<style:master-page ") {
        let from = &rest[at..];
        let open = from.find('>').expect("an unclosed tag");
        let end =
            if from[..open].ends_with('/') { open + 1 } else { from.find("</style:master-page>").expect("no end") + "</style:master-page>".len() };
        out.push(&from[..end]);
        rest = &from[end..];
    }
    out
}

/// The value of the attribute `name` of the start tag at the front of `element`.
pub fn attr<'a>(element: &'a str, name: &str) -> Option<&'a str> {
    let tag = &element[..element.find('>')?];
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(&tag[at..at + tag[at..].find('"')?])
}

/// The master page element whose display name is `display`.
pub fn master<'a>(styles: &'a str, display: &str) -> &'a str {
    masters(styles).into_iter().find(|m| attr(m, "style:display-name") == Some(display)).unwrap_or_else(|| panic!("no master {display} in {styles}"))
}

/// The master page element whose `style:name` is `name`.
pub fn master_named<'a>(styles: &'a str, name: &str) -> &'a str {
    masters(styles).into_iter().find(|m| attr(m, "style:name") == Some(name)).unwrap_or_else(|| panic!("no master named {name} in {styles}"))
}

/// The master page the `draw:page` called `page` names.
pub fn page_master(content: &str, page: &str) -> String {
    let at = content.find(&format!("<draw:page draw:name=\"{page}\"")).unwrap_or_else(|| panic!("no page {page}: {content}"));
    attr(&content[at..], "draw:master-page-name").unwrap_or_else(|| panic!("no master on {page}")).to_owned()
}

/// The page layout `name` of `styles`.
pub fn layout<'a>(styles: &'a str, name: &str) -> &'a str {
    let at = styles.find(&format!("<style:page-layout style:name=\"{name}\"")).unwrap_or_else(|| panic!("no layout {name}: {styles}"));
    &styles[at..at + styles[at..].find("</style:page-layout>").expect("no end of layout")]
}

#[track_caller]
pub fn assert_second_save_is_no_edit(doc: &Document, saved: &Written) {
    let again = real(doc, &saved.bytes, &saved.index).unwrap_or_else(|e| panic!("the second save was refused: {} ({e})", e.class()));
    assert!(!again.edited, "a second save of what a save wrote is no edit");
    assert_eq!(again.bytes, saved.bytes, "and the bytes are the same");
}

/// The package without DiaCraft's document file, as a LibreOffice save leaves it.
pub fn without_docfile(bytes: &[u8]) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let mut writer = ArchiveWriter::new();
    for entry in package.entries() {
        if entry.name.ends_with('/') || entry.name == "DiaCraft/document.xml" {
            continue;
        }
        let data = package.part(&entry.name).unwrap().to_vec();
        let method = if entry.name == "mimetype" { Method::Stored } else { Method::Deflated };
        writer.add(&entry.name, &data, method).unwrap();
    }
    writer.finish().unwrap()
}

/// The shapes of a page by name.
pub fn shape_names(page: &Page) -> Vec<String> {
    page.shapes.iter().map(|s| s.name_u.as_deref().unwrap_or_default().to_owned()).collect()
}

/// The pin of the first shape of the page named `name`.
pub fn pin_of(doc: &Document, name: &str) -> (f64, f64) {
    let shape = named(doc, name).shapes.get(0).expect("a shape");
    (num_of(shape, "PinX"), num_of(shape, "PinY"))
}

fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

// ------------------------------------------------------------------------------------------------------------------------------ V126: a background page

#[test]
fn a_new_background_page_is_a_master_page_that_holds_its_shapes_and_the_page_names_it() {
    let doc = v126();
    let saved = written(&doc);
    let (content, styles) = (part(&saved.bytes, "content.xml"), part(&saved.bytes, "styles.xml"));
    assert!(!content.contains("draw:name=\"Background-1\""), "no draw:page for the background page: {content}");
    let bg = master(&styles, "Background-1");
    assert!(bg.contains("<draw:custom-shape"), "{bg}");
    assert!(bg.contains("svg:x=\"1in\"") && bg.contains("svg:y=\"0.5in\""), "{bg}");
    let page_layout = layout(&styles, attr(bg, "style:page-layout-name").expect("a layout"));
    assert!(page_layout.contains("fo:page-width=\"8.5in\"") && page_layout.contains("fo:page-height=\"11in\""), "{page_layout}");
    // The shape's automatic style is the styles part's own, and not the content part's.
    let style = attr(&bg[bg.find("<draw:custom-shape").unwrap()..], "draw:style-name").expect("a style");
    assert!(styles.contains(&format!("style:name=\"{style}\" style:family=\"graphic\"")), "{styles}");
    assert!(!content.contains(&format!("style:name=\"{style}\" style:family=\"graphic\"")), "{content}");
    // The page names it.
    assert_eq!(Some(page_master(&content, "Page-1").as_str()), attr(bg, "style:name"));
    let back = read_back(&saved.bytes);
    assert_eq!(page_names(&back), ["Page-1", "Background-1"]);
    assert!(named(&back, "Background-1").background && !named(&back, "Page-1").background);
    assert_eq!(back_name(&back, "Page-1").as_deref(), Some("Background-1"));
    assert_eq!(shape_names(named(&back, "Background-1")), ["Box"]);
    assert!(close(pin_of(&back, "Background-1"), (2.0, 10.0)), "{:?}", pin_of(&back, "Background-1"));
    assert!(named(&back, "Page-1").shapes.is_empty());
    assert_eq!(masters(&styles).len(), 1, "no master page that no page names: {styles}");
    assert_second_save_is_no_edit(&doc, &saved);
    // And the file read again, saved, is no edit.
    let o = open_bytes(saved.bytes.clone());
    let again = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!again.edited);
    assert_eq!(again.bytes, o.bytes);
}

#[test]
fn a_background_page_put_before_the_page_that_names_it_is_written_and_saved_again_as_no_edit() {
    // A VSDX drawing lists its background pages first.
    let mut doc = v126();
    let bg = doc.pages.remove(1).unwrap();
    doc.pages.insert(0, bg).unwrap_or_else(|_| panic!("no room for a page"));
    let saved = written(&doc);
    let back = read_back(&saved.bytes);
    assert_eq!(back_name(&back, "Page-1").as_deref(), Some("Background-1"));
    assert_eq!(shape_names(named(&back, "Background-1")), ["Box"]);
    assert_second_save_is_no_edit(&doc, &saved);
}

#[test]
fn a_move_of_the_background_s_rectangle_after_a_reopen_changes_its_svg_x_alone() {
    let saved = written(&v126());
    let mut o = open_bytes(saved.bytes.clone());
    let at = o.doc.pages.iter().position(|p| p.background).unwrap();
    let id = o.doc.pages.get(at).unwrap().shapes.get(0).unwrap().id;
    crate::write::plan::write_core::move_by(&mut o.doc, at, id, 2.54, 0.0);
    let moved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let (before, after) = (part(&o.bytes, "styles.xml"), part(&moved.bytes, "styles.xml"));
    assert_eq!(after, before.replacen("svg:x=\"1in\"", "svg:x=\"2in\"", 1), "only that attribute changes");
    assert_eq!(part(&moved.bytes, "content.xml"), part(&o.bytes, "content.xml"));
    let back = read_back(&moved.bytes);
    assert!(close(pin_of(&back, "Background-1"), (3.0, 10.0)));
    assert_second_save_is_no_edit(&o.doc, &moved);
}

// ------------------------------------------------------------------------------------------------------------------------------ V127: a page of another size

#[test]
fn a_page_of_another_size_names_a_copy_of_the_master_page_made_for_its_size() {
    let doc = v127();
    let saved = written(&doc);
    let (content, styles) = (part(&saved.bytes, "content.xml"), part(&saved.bytes, "styles.xml"));
    let first = master(&styles, "Background-1");
    let first_name = attr(first, "style:name").unwrap();
    let copy_name = page_master(&content, "Page-2");
    assert_ne!(copy_name, first_name, "the other size has a master page of its own");
    assert_eq!(page_master(&content, "Page-1"), first_name);
    let copy = master_named(&styles, &copy_name);
    let page_layout = layout(&styles, attr(copy, "style:page-layout-name").unwrap());
    assert!(page_layout.contains("fo:page-width=\"11in\"") && page_layout.contains("fo:page-height=\"8.5in\""), "{page_layout}");
    // The lower-left corners meet: the rectangle lies above the page and is cut off.
    assert!(copy.contains("svg:y=\"-2in\""), "{copy}");
    let docfile = part(&saved.bytes, "DiaCraft/document.xml");
    assert!(docfile.contains(&format!("master=\"{copy_name}\"")) && docfile.contains(&format!("copy-of=\"{first_name}\"")), "{docfile}");
    let back = read_back(&saved.bytes);
    assert_eq!(page_names(&back), ["Page-1", "Page-2", "Background-1"]);
    assert_eq!(back_name(&back, "Page-1").as_deref(), Some("Background-1"));
    assert_eq!(back_name(&back, "Page-2").as_deref(), Some("Background-1"));
    assert!((num_of_page(&back, "Page-2", "PageWidth") - 11.0).abs() < 1e-9);
    assert_second_save_is_no_edit(&doc, &saved);
    // Without the document file the copy is a background page of its own.
    let (stripped, _) = read(&without_docfile(&saved.bytes), &Limits::default()).unwrap();
    assert_eq!(stripped.pages.iter().filter(|p| p.background).count(), 2, "{:?}", page_names(&stripped));
}

fn num_of_page(doc: &Document, page: &str, cell: &str) -> f64 {
    named(doc, page).sheet.cell(cell).and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN)
}

// ------------------------------------------------------------------------------------------------------------------------------ V128: a chain

// A master page holds its own background page's shapes alone, and the chain is DiaCraft's data.
#[test]
fn a_background_of_a_background_keeps_one_level_in_the_markup_and_the_chain_in_diacraft_s_data() {
    let doc = v128();
    let saved = written(&doc);
    let (content, styles) = (part(&saved.bytes, "content.xml"), part(&saved.bytes, "styles.xml"));
    let c_name = attr(master(&styles, "C"), "style:name").unwrap().to_owned();
    let (b, c) = (master(&styles, "B"), master(&styles, "C"));
    assert_eq!(page_master(&content, "Page-1"), attr(b, "style:name").unwrap());
    assert_eq!(b.matches("<draw:custom-shape").count(), 1, "B's own rectangle alone: {b}");
    assert_eq!(c.matches("<draw:custom-shape").count(), 1, "{c}");
    assert!(!styles.contains("copy-of") && !content.contains("copy-of"), "no copy is marked: {styles}");
    let docfile = part(&saved.bytes, "DiaCraft/document.xml");
    assert!(docfile.contains(&format!("back=\"{c_name}\"")), "{docfile}");
    let back = read_back(&saved.bytes);
    assert_eq!(back_name(&back, "Page-1").as_deref(), Some("B"));
    assert_eq!(back_name(&back, "B").as_deref(), Some("C"));
    assert_eq!(back_name(&back, "C"), None);
    assert_eq!(shape_names(named(&back, "B")), ["Box"]);
    assert_eq!(shape_names(named(&back, "C")), ["Oval"]);
    assert_second_save_is_no_edit(&doc, &saved);
    // Without the document file (as a LibreOffice save leaves it) the first level is what is left, and no shape is lost.
    let (stripped, _) = read(&without_docfile(&saved.bytes), &Limits::default()).unwrap();
    assert_eq!(stripped.pages.iter().filter(|p| p.background).count(), 2);
    assert_eq!(stripped.pages.iter().map(|p| p.shapes.len()).sum::<usize>(), 2);
}

#[test]
fn a_move_of_the_far_background_s_shape_changes_its_own_master_page_alone() {
    let saved = written(&v128());
    let mut o = open_bytes(saved.bytes.clone());
    let at = o.doc.pages.iter().position(|p| &*p.name == "C").unwrap();
    let id = o.doc.pages.get(at).unwrap().shapes.get(0).unwrap().id;
    crate::write::plan::write_core::move_by(&mut o.doc, at, id, 2.54, 0.0);
    let moved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let (before, after) = (part(&o.bytes, "styles.xml"), part(&moved.bytes, "styles.xml"));
    assert_eq!(master(&after, "B"), master(&before, "B"));
    assert_ne!(master(&after, "C"), master(&before, "C"));
    let back = read_back(&moved.bytes);
    assert!(close(pin_of(&back, "C"), (5.0, 4.0)));
    assert_eq!(back_name(&back, "B").as_deref(), Some("C"));
    assert_second_save_is_no_edit(&o.doc, &moved);
}

#[test]
fn a_background_page_s_own_background_cleared_or_set_is_kept_in_diacraft_s_data() {
    let saved = written(&v128());
    let mut o = open_bytes(saved.bytes.clone());
    let at = o.doc.pages.iter().position(|p| &*p.name == "B").unwrap();
    page_mut(&mut o.doc, at).back_page = None;
    let cleared = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(part(&cleared.bytes, "styles.xml"), part(&o.bytes, "styles.xml"), "only DiaCraft's data says the chain");
    let back = read_back(&cleared.bytes);
    assert_eq!(back_name(&back, "B"), None);
    assert!(named(&back, "C").background);
    assert_second_save_is_no_edit(&o.doc, &cleared);
}

// ------------------------------------------------------------------------------------------------------------------------------ V130: a save into the file

fn v126_opened() -> Open {
    open_bytes(written(&v126()).bytes)
}

#[test]
fn a_background_page_cleared_from_its_page_leaves_its_master_page_and_the_page_names_one_with_no_shapes() {
    let mut o = v126_opened();
    page_mut(&mut o.doc, 0).back_page = None;
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let (content, styles) = (part(&saved.bytes, "content.xml"), part(&saved.bytes, "styles.xml"));
    let name = page_master(&content, "Page-1");
    assert!(!master_named(&styles, &name).contains("<draw:"), "{styles}");
    assert!(master(&styles, "Background-1").contains("<draw:custom-shape"), "{styles}");
    let back = read_back(&saved.bytes);
    assert_eq!(back_name(&back, "Page-1"), None);
    assert!(named(&back, "Background-1").background);
    assert_second_save_is_no_edit(&o.doc, &saved);
}

#[test]
fn a_background_page_deleted_takes_its_master_page_out() {
    let mut o = v126_opened();
    page_mut(&mut o.doc, 0).back_page = None;
    o.doc.pages.remove(1);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let (content, styles) = (part(&saved.bytes, "content.xml"), part(&saved.bytes, "styles.xml"));
    assert!(!styles.contains("Background-1"), "{styles}");
    let name = page_master(&content, "Page-1");
    assert!(!master_named(&styles, &name).contains("<draw:"), "{styles}");
    let back = read_back(&saved.bytes);
    assert_eq!(page_names(&back), ["Page-1"]);
    assert_second_save_is_no_edit(&o.doc, &saved);
}

#[test]
fn a_new_background_page_named_by_a_page_of_the_file_gets_a_new_master_page() {
    let mut o = v126_opened();
    let shapes = vec![rect_in(1, "Other", (5.0, 5.0), (1.0, 1.0))];
    let bg = background(&o.doc, 7, "Second", shapes);
    o.doc.pages.push(Arc::new(bg));
    page_mut(&mut o.doc, 0).back_page = Some(7);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let (content, styles) = (part(&saved.bytes, "content.xml"), part(&saved.bytes, "styles.xml"));
    assert_eq!(Some(page_master(&content, "Page-1").as_str()), attr(master(&styles, "Second"), "style:name"));
    assert!(master(&styles, "Second").contains("<draw:custom-shape"));
    assert!(master(&styles, "Background-1").contains("<draw:custom-shape"), "the first stays: {styles}");
    let back = read_back(&saved.bytes);
    assert_eq!(back_name(&back, "Page-1").as_deref(), Some("Second"));
    assert_eq!(shape_names(named(&back, "Second")), ["Other"]);
    assert_second_save_is_no_edit(&o.doc, &saved);
}

#[test]
fn the_undo_of_each_change_before_the_save_is_no_edit() {
    let o = v126_opened();
    let mut doc = o.doc.clone();
    page_mut(&mut doc, 0).back_page = None;
    page_mut(&mut doc, 0).back_page = o.doc.pages.get(0).unwrap().back_page;
    let removed = doc.pages.remove(1).unwrap();
    doc.pages.insert(1, removed).unwrap_or_else(|_| panic!("no room for a page"));
    let saved = real(&doc, &o.bytes, &o.index).unwrap();
    assert!(!saved.edited);
    assert_eq!(saved.bytes, o.bytes);
}

#[test]
fn a_background_page_resized_moves_the_page_that_keeps_its_size_to_a_copy() {
    let mut o = v126_opened();
    let at = o.doc.pages.iter().position(|p| p.background).unwrap();
    set_page_size(&mut o.doc, at, (8.5, 14.0));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let (content, styles) = (part(&saved.bytes, "content.xml"), part(&saved.bytes, "styles.xml"));
    let own = master(&styles, "Background-1");
    assert!(layout(&styles, attr(own, "style:page-layout-name").unwrap()).contains("fo:page-height=\"14in\""), "{styles}");
    let named_master = page_master(&content, "Page-1");
    assert_ne!(Some(named_master.as_str()), attr(own, "style:name"));
    let copy = master_named(&styles, &named_master);
    assert!(layout(&styles, attr(copy, "style:page-layout-name").unwrap()).contains("fo:page-height=\"11in\""), "{styles}");
    let back = read_back(&saved.bytes);
    assert_eq!(back_name(&back, "Page-1").as_deref(), Some("Background-1"));
    assert!((num_of_page(&back, "Background-1", "PageHeight") - 14.0).abs() < 1e-9);
    assert!((num_of_page(&back, "Page-1", "PageHeight") - 11.0).abs() < 1e-9);
    assert!(close(pin_of(&back, "Background-1"), (2.0, 10.0)), "the shape stays where it was from the bottom");
    assert_second_save_is_no_edit(&o.doc, &saved);
    // And a page resized to the background's size names the background's own master page again.
    let mut again = open_bytes(saved.bytes.clone());
    set_page_size(&mut again.doc, 0, (8.5, 14.0));
    let both = real(&again.doc, &again.bytes, &again.index).unwrap_or_else(|e| panic!("{e}"));
    let (content, styles) = (part(&both.bytes, "content.xml"), part(&both.bytes, "styles.xml"));
    assert_eq!(Some(page_master(&content, "Page-1").as_str()), attr(master(&styles, "Background-1"), "style:name"));
    assert_eq!(masters(&styles).len(), 1, "the copy no page needs is gone: {styles}");
}

#[test]
fn a_page_whose_back_page_names_no_background_page_is_refused_in_words() {
    // `.odg` says a page's background only by the master page it names, so such a value has no place; it is not dropped without a word.
    for (what, back) in [("no page", 99), ("the page itself", 0)] {
        let mut doc = v126();
        page_mut(&mut doc, 0).back_page = Some(back);
        match write_with(&doc, None, &WriteOptions::default()) {
            Err(e) => assert!(e.to_string().contains("names no background page"), "{what}: {e}"),
            Ok(_) => panic!("{what}: saved, with the BackPage dropped"),
        }
    }
}

fn set_page_cell(doc: &mut Document, at: usize, name: &str, value: f64, unit: Option<&str>) {
    let cell = Cell::read(None, Some(&value.to_string()), unit, None, &mut 1_000);
    Arc::make_mut(&mut page_mut(doc, at).sheet).set_cell(&CellAddr::direct(name), cell).expect("a cell the page takes");
}

/// The margins and the print orientation of the page named `page`.
fn paper_of(doc: &Document, page: &str) -> [f64; 5] {
    ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin", "PrintPageOrientation"].map(|cell| num_of_page(doc, page, cell))
}

/// Only a different width or height makes a copy. A page design has margins 0 behind a page with margins of its own: the page names the background page's
/// own master page, and its margins and orientation are in DiaCraft's data.
#[test]
fn a_page_that_differs_only_in_margins_names_the_background_s_own_master_page_and_keeps_its_own() {
    let mut doc = v126();
    for (page, margin, way) in [(0, 0.25, 2.0), (1, 0.0, 1.0)] {
        for cell in MARGINS {
            set_page_cell(&mut doc, page, cell, margin, Some("IN"));
        }
        set_page_cell(&mut doc, page, "PrintPageOrientation", way, None);
    }
    let saved = written(&doc);
    let (content, styles) = (part(&saved.bytes, "content.xml"), part(&saved.bytes, "styles.xml"));
    assert_eq!(masters(&styles).len(), 1, "no copy for margins or orientation: {styles}");
    assert_eq!(Some(page_master(&content, "Page-1").as_str()), attr(master(&styles, "Background-1"), "style:name"));
    let back = read_back(&saved.bytes);
    assert_eq!(paper_of(&back, "Page-1"), [0.25, 0.25, 0.25, 0.25, 2.0]);
    assert_eq!(paper_of(&back, "Background-1"), [0.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(back_name(&back, "Page-1").as_deref(), Some("Background-1"));
    assert_second_save_is_no_edit(&doc, &saved);
    // A margin changed after a reopen, on the page and then on the background page: still one master page, and each page keeps its own.
    for (at, page, other) in [(0, "Page-1", "Background-1"), (1, "Background-1", "Page-1")] {
        let mut o = open_bytes(saved.bytes.clone());
        set_page_cell(&mut o.doc, at, "PageLeftMargin", 0.5, Some("IN"));
        let moved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{page}: {e}"));
        let styles = part(&moved.bytes, "styles.xml");
        assert_eq!(masters(&styles).len(), 1, "{page}: {styles}");
        let read = read_back(&moved.bytes);
        assert_eq!(paper_of(&read, page)[0], 0.5, "{page}");
        assert_eq!(paper_of(&read, other), paper_of(&back, other), "{page}: the other page keeps its own");
        assert_second_save_is_no_edit(&o.doc, &moved);
    }
}

/// Two pages of one size, another than their background page's, share one copy of its master page whatever their margins; each keeps its own, in a first save, in a save into the file with no
/// edit, and after a margin of one of them changed.
#[test]
fn pages_of_one_size_and_other_margins_share_one_copy_and_keep_their_own() {
    let mut doc = v127();
    let mut third = page_like_first(&doc, 4, "Page-3", Vec::new());
    third.back_page = Some(2);
    third.sheet = Arc::clone(&doc.pages.get(1).expect("Page-2").sheet);
    doc.pages.insert(2, Arc::new(third)).unwrap_or_else(|_| panic!("no room for a page"));
    for (page, margin) in [(0, 0.25), (1, 0.5), (2, 0.75)] {
        set_page_cell(&mut doc, page, "PageLeftMargin", margin, Some("IN"));
    }
    let background = doc.pages.iter().position(|p| p.background).expect("a background page");
    set_page_cell(&mut doc, background, "PageLeftMargin", 0.0, Some("IN"));
    let saved = written(&doc);
    let (content, styles) = (part(&saved.bytes, "content.xml"), part(&saved.bytes, "styles.xml"));
    assert_eq!(masters(&styles).len(), 2, "the background page's master page and one copy: {styles}");
    assert_eq!(page_master(&content, "Page-2"), page_master(&content, "Page-3"));
    let left = |doc: &Document| ["Page-1", "Page-2", "Page-3", "Background-1"].map(|page| num_of_page(doc, page, "PageLeftMargin"));
    assert_eq!(left(&read_back(&saved.bytes)), [0.25, 0.5, 0.75, 0.0]);
    assert_second_save_is_no_edit(&doc, &saved);
    let o = open_bytes(saved.bytes.clone());
    let again = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert!(!again.edited, "a save of what was read is no edit");
    for at in [1, 2] {
        let mut o = open_bytes(saved.bytes.clone());
        set_page_cell(&mut o.doc, at, "PageLeftMargin", 1.0, Some("IN"));
        let moved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(masters(&part(&moved.bytes, "styles.xml")).len(), 2);
        let mut wanted = [0.25, 0.5, 0.75, 0.0];
        wanted[at] = 1.0;
        assert_eq!(left(&read_back(&moved.bytes)), wanted, "page {at}");
        assert_second_save_is_no_edit(&o.doc, &moved);
    }
    // And with a change of something else, the margins read from the file stay.
    let mut o = open_bytes(saved.bytes.clone());
    let at = o.doc.pages.iter().position(|p| p.background).expect("a background page");
    let id = o.doc.pages.get(at).expect("it").shapes.get(0).expect("a shape").id;
    crate::write::plan::write_core::move_by(&mut o.doc, at, id, 2.54, 0.0);
    let moved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(left(&read_back(&moved.bytes)), [0.25, 0.5, 0.75, 0.0], "after an edit of the background page");
}

// ------------------------------------------------------------------------------------------------------------------------------ R13: no page layout is left that no master page names

/// Every page layout of `styles` is named by a master page of it.
fn assert_every_layout_is_named(styles: &str, what: &str) {
    let named: Vec<&str> = masters(styles).into_iter().filter_map(|m| attr(m, "style:page-layout-name")).collect();
    let mut rest = styles;
    while let Some(at) = rest.find("<style:page-layout ") {
        let layout = attr(&rest[at..], "style:name").unwrap_or_else(|| panic!("{what}: a layout with no name"));
        assert!(named.contains(&layout), "{what}: the layout {layout} is named by no master page: {styles}");
        rest = &rest[at + 1..];
    }
}

/// R13 ("a master page or layout that no page names after a save is removed"): the master page `Default` of the package the model writer makes goes when each page names another, and so does its
/// layout; a background page taken away takes its master page and the layout nothing else names.
#[test]
fn a_page_layout_that_no_master_page_names_after_the_save_is_taken_out() {
    for (what, doc) in [("v126", v126()), ("v127", v127()), ("v128", v128())] {
        let saved = written(&doc);
        assert_every_layout_is_named(&part(&saved.bytes, "styles.xml"), what);
        assert_second_save_is_no_edit(&doc, &saved);
    }
    // A background page of its own size taken away: the page names a master page with no shapes, which may take its layout.
    let mut o = open_bytes(written(&v127()).bytes);
    for at in 0..o.doc.pages.len() {
        page_mut(&mut o.doc, at).back_page = None;
    }
    let at = o.doc.pages.iter().position(|p| p.background).expect("a background page");
    o.doc.pages.remove(at);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert_every_layout_is_named(&part(&saved.bytes, "styles.xml"), "a background page taken away");
    assert_second_save_is_no_edit(&o.doc, &saved);
    // A background page resized, so that the page that kept its size moves to a copy.
    let mut o = v126_opened();
    let at = o.doc.pages.iter().position(|p| p.background).expect("a background page");
    set_page_size(&mut o.doc, at, (8.5, 14.0));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert_every_layout_is_named(&part(&saved.bytes, "styles.xml"), "a background page resized");
}
